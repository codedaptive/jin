//! Building one package's test binaries.

use super::cargo_graph::{cargo_graph, Compilation};

use super::rows_from_dep_info::rows_from_dep_info;
use super::{Cargo, CargoBuild};
use cjin_rows::WT;
use std::path::{Path, PathBuf};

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
        if !self.listing_only {
            let compiled = super::compiled_inputs::compiled_inputs(&out, workspace, &target, &meta, self.ctx.evaluator)?;
            self.compiled.lock().unwrap_or_else(|e| e.into_inner()).extend(compiled);
            self.outputs.lock().unwrap_or_else(|e| e.into_inner()).collect(self, workspace, &meta, &out)?;
        }
        let messages: Vec<serde_json::Value> = out.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
        let mut by_manifest: std::collections::HashMap<PathBuf, Vec<&serde_json::Value>> = std::collections::HashMap::new();
        for m in &messages {
            if let Some(path) = m["manifest_path"].as_str() {
                by_manifest.entry(PathBuf::from(path)).or_default().push(m);
            }
        }
        let mut docs = if self.listing_only { None } else { super::list_doctests::list_doctests(workspace, &packages, &meta, self.ctx.evaluator.top()) };
        for root in wanted {
            let manifest = self.ctx.evaluator.top().join(root).join("Cargo.toml");
            let ours = by_manifest.get(&manifest).map(Vec::as_slice).unwrap_or(&[]);
            let mut build = build_of(self, root, workspace, &target, ours)?;
            build.doctests = docs.as_mut().and_then(|docs| docs.remove(root));
            self.builds.lock().unwrap_or_else(|e| e.into_inner()).insert(root.clone(), Ok(build));
        }
        Ok(())
    }
}

fn build_of(runner: &Cargo, root: &str, workspace: &Path, target_dir: &Path, messages: &[&serde_json::Value]) -> Result<CargoBuild, String> {
    let (graph, has_lib) = if runner.listing_only {
        (Vec::new(), false)
    } else {
        cargo_graph(runner, root, Compilation::Harness, None)?
    };
    let mut build = CargoBuild {
        workspace: workspace.to_path_buf(),
        target_dir: target_dir.to_path_buf(),
        has_lib,
        graph,
        ..CargoBuild::default()
    };
    for &m in messages {
        if m["reason"] != "compiler-artifact" {
            continue;
        }
        if runner.listing_only {
            if m["profile"]["test"] == false {
                if let Some(paths) = normal_lib_paths(m, &build, runner.ctx.evaluator)? {
                    if let Some(name) = m["target"]["name"].as_str() {
                        build.normal.insert(format!("unit/{name}"), paths);
                    }
                }
            }
        } else if let Some(rows) = super::library::library_rows(m, &build, runner.ctx.evaluator)? {
            build.library_target = m["target"]["name"].as_str().map(String::from);
            build.library = rows;
        }
        let is_test = m["profile"]["test"] == true;
        let (Some(exe), Some(name)) = (m["executable"].as_str(), m["target"]["name"].as_str()) else { continue };
        let Some(kind) = harness_kind(&m["target"]) else { continue };
        if is_test {
            build.binaries.insert(format!("{kind}/{name}"), PathBuf::from(exe));
        } else if kind == "bin" {
            let info = Path::new(exe).with_extension("d");
            if runner.listing_only {
                if let Ok(paths) = super::dep_info_paths::dep_info_paths(&info, &build.workspace, &build.target_dir, runner.ctx.evaluator) {
                    build.normal.insert(format!("bin/{name}"), paths);
                }
            } else if let Ok(read) = rows_from_dep_info(&info, &build.workspace, &build.target_dir, runner.ctx.evaluator) {
                build.normal.insert(format!("bin/{name}"), read.into_iter().filter(|r| r.kind == WT).map(|r| r.name).collect());
            }
        }
    }
    if !runner.listing_only {
        if let Some(name) = &build.library_target {
            let read = build.library.iter().filter(|r| r.kind == WT).map(|r| r.name.clone()).collect();
            build.normal.insert(format!("unit/{name}"), read);
        }
        super::library::separate_profiles(&mut build, runner.ctx.evaluator)?;
    }
    Ok(build)
}

fn normal_lib_paths(m: &serde_json::Value, build: &CargoBuild, evaluator: &dyn cjin_rows::RowSource)
    -> Result<Option<std::collections::BTreeSet<String>>, String> {
    for file in m["filenames"].as_array().into_iter().flatten().filter_map(|v| v.as_str()) {
        let path = Path::new(file);
        if !matches!(path.extension().and_then(|e| e.to_str()), Some("rmeta" | "rlib")) {
            continue;
        }
        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()).and_then(|s| s.strip_prefix("lib")) {
            let info = path.with_file_name(format!("{stem}.d"));
            if info.is_file() {
                return super::dep_info_paths::dep_info_paths(&info, &build.workspace, &build.target_dir, evaluator).map(Some);
            }
        }
    }
    Ok(None)
}

/// The kind a test of Cargo target `target` (an entry of `cargo metadata`'s targets, or a compiler message's) has in
/// its id: `test` for a `tests/` target, `unit` for a library's or procedural macro's own tests, `bin` for a program's
/// own tests, so a library and a program of one name never share an id; None for a target whose tests are not listed.
pub(super) fn harness_kind(target: &serde_json::Value) -> Option<&'static str> {
    let kinds = target["kind"].as_array()?;
    if kinds.iter().any(|k| k == "test") {
        Some("test")
    } else if kinds.iter().any(|k| k == "lib" || k == "proc-macro") {
        Some("unit")
    } else if kinds.iter().any(|k| k == "bin") {
        Some("bin")
    } else {
        None
    }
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
