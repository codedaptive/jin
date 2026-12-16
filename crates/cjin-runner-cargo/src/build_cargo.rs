//! Building one package's test binaries.

use super::cargo_graph::{cargo_graph, Compilation};

use super::{Cargo, CargoBuild};
use std::path::PathBuf;

/// Build the package once per invocation and keep each test binary by kind and target,
/// and the package's local compilation graph. A failed build is an error.
pub(super) fn build_cargo(runner: &Cargo, root: &str) -> Result<CargoBuild, String> {
    runner.prebuild_cargo(&[root.to_owned()]);
    runner.builds.lock().unwrap_or_else(|e| e.into_inner()).get(root).cloned()
        .unwrap_or_else(|| Err(format!("{root}: cargo built no test target")))
}

impl Cargo<'_> {
    /// Builds the packages of `roots` together, one cargo build per workspace, and nothing else (ruling 42).
    pub fn prebuild_cargo(&self, roots: &[String]) {
        let todo: Vec<String> =
            roots.iter().filter(|r| !self.builds.lock().unwrap_or_else(|e| e.into_inner()).contains_key(*r)).cloned().collect();
        let mut by_workspace: std::collections::BTreeMap<PathBuf, Vec<String>> = std::collections::BTreeMap::new();
        for root in todo.into_iter().collect::<std::collections::BTreeSet<_>>() {
            by_workspace.entry(super::workspace_meta::workspace_of(self, &root)).or_default().push(root);
        }
        for (workspace, wanted) in by_workspace {
            if let Err(error) = self.build_workspace(&workspace, &wanted) {
                let mut builds = self.builds.lock().unwrap_or_else(|e| e.into_inner());
                for root in wanted {
                    builds.insert(root, Err(error.clone()));
                }
            }
        }
    }

    pub(super) fn build_workspace(&self, workspace: &std::path::Path, wanted: &[String]) -> Result<(), String> {
        let mut meta = self.workspace_meta(&wanted[0])?;
        if self.reads.is_some() {
            meta = self.hold_target(&wanted[0], meta)?;
        }
        let mut packages = Vec::new();
        let mut ids = Vec::new();
        for root in wanted {
            let manifest = self.ctx.evaluator.top().join(root).join("Cargo.toml");
            let package = meta["packages"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|p| p["manifest_path"].as_str().map(std::path::Path::new) == Some(manifest.as_path()));
            if let Some((name, id)) = package.and_then(|p| Some((p["name"].as_str()?, p["id"].as_str()?))) {
                packages.push((name.to_string(), root.to_string()));
                ids.push(id.to_string());
            }
        }
        if ids.is_empty() {
            return Err(format!("{}: no package of the workspace has its manifest there", wanted.join(", ")));
        }
        let out = self.compile(workspace, &meta, &ids)?;
        let target = PathBuf::from(meta["target_directory"].as_str().ok_or("missing target directory")?);
        let compiled = super::compiled_inputs::compiled_inputs(&out, workspace, &target, &meta, self.ctx.evaluator)?;
        self.compiled.lock().unwrap_or_else(|e| e.into_inner()).extend(compiled);
        self.outputs.lock().unwrap_or_else(|e| e.into_inner()).collect(self, workspace, &meta, &out)?;
        let mut docs = if self.listing_only { None } else { super::list_doctests::list_doctests(workspace, &packages, &meta, self.ctx.evaluator.top()) };
        for root in wanted {
            let mut build = build_of(self, root, &out)?;
            build.doctests = docs.as_mut().and_then(|docs| docs.remove(root));
            self.builds.lock().unwrap_or_else(|e| e.into_inner()).insert(root.clone(), Ok(build));
        }
        Ok(())
    }
}

fn build_of(runner: &Cargo, root: &str, out: &str) -> Result<CargoBuild, String> {
    let workspace = super::workspace_meta::workspace_of(runner, root);
    let (graph, has_lib) = cargo_graph(runner, root, Compilation::Harness)?;
    let meta = runner.workspace_meta(root)?;
    let target_dir = PathBuf::from(meta["target_directory"].as_str().ok_or("missing target directory")?);
    let mut build = CargoBuild { workspace, target_dir, has_lib, graph, ..CargoBuild::default() };
    let wanted = runner.ctx.evaluator.top().join(root).join("Cargo.toml");
    for line in out.lines() {
        let Ok(m) = serde_json::from_str::<serde_json::Value>(line) else { continue };
        let ours = m["manifest_path"].as_str().map(PathBuf::from) == Some(wanted.clone());
        if ours {
            if let Some(rows) = super::library::library_rows(&m, &build, runner.ctx.evaluator)? {
                build.library_target = m["target"]["name"].as_str().map(String::from);
                build.library = rows;
            }
        }
        let is_test = m["reason"] == "compiler-artifact" && m["profile"]["test"] == true && ours;
        let (Some(exe), Some(name)) = (m["executable"].as_str(), m["target"]["name"].as_str()) else { continue };
        let kinds = m["target"]["kind"].as_array().cloned().unwrap_or_default();
        let kind = if kinds.iter().any(|k| k == "test") {
            "test"
        } else if kinds.iter().any(|k| k == "lib" || k == "bin" || k == "proc-macro") {
            "unit"
        } else {
            continue;
        };
        if is_test {
            build.binaries.insert(format!("{kind}/{name}"), PathBuf::from(exe));
        }
    }
    super::library::separate_profiles(&mut build, runner.ctx.evaluator)?;
    Ok(build)
}

/// The cargo to run: `CARGO` when set, else `~/.cargo/bin/cargo` when it exists, else `cargo` on PATH.
pub(super) fn cargo() -> String {
    if let Some(cargo) = std::env::var_os("CARGO") {
        return cargo.to_string_lossy().into_owned();
    }
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default().join(".cargo/bin/cargo");
    if home.is_file() {
        home.to_string_lossy().into_owned()
    } else {
        "cargo".to_string()
    }
}
