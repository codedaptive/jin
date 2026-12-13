//! Building one package's test binaries.

use super::cargo_graph::cargo_graph;

use super::{Cargo, CargoBuild};
use std::path::PathBuf;

/// `cargo test --no-run` for the package at `root`, once per invocation: each test binary by `<kind>/<target>`,
/// and the package's local compilation graph. A failed build is an error.
pub(super) fn build_cargo(runner: &Cargo, root: &str) -> Result<CargoBuild, String> {
    if let Some(build) = runner.builds.lock().unwrap_or_else(|e| e.into_inner()).get(root) {
        return Ok(build.clone());
    }
    let manifest = runner.ctx.evaluator.top().join(root).join("Cargo.toml");
    let manifest = manifest.to_string_lossy();
    let out = super::run_command::run_command(
        &cargo(),
        &["test", "--no-run", "--message-format=json", "--manifest-path", &manifest],
        runner.ctx.evaluator.top(),
    )?;
    store_builds(runner, &[root.to_string()], &out)?;
    runner
        .builds
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(root)
        .cloned()
        .ok_or_else(|| format!("{root}: cargo built no test target"))
}

impl Cargo<'_> {
    /// Builds the test binaries of every package of `roots` not built yet in this invocation, in one cargo run per
    /// workspace (much faster than one per package). Each run selects every configured cargo root of that workspace,
    /// not only the ones wanted, so cargo unifies features the same way every time and never rebuilds a dependency
    /// for a different package set. A package that fails to build is left for `build_cargo` to report.
    pub fn prebuild_cargo(&self, roots: &[String]) {
        let todo: Vec<String> =
            roots.iter().filter(|r| !self.builds.lock().unwrap_or_else(|e| e.into_inner()).contains_key(*r)).cloned().collect();
        let mut by_workspace: std::collections::BTreeMap<PathBuf, Vec<String>> = std::collections::BTreeMap::new();
        for root in todo {
            by_workspace.entry(super::workspace_meta::workspace_of(self, &root)).or_default().push(root);
        }
        let all_roots: Vec<&String> = self.ctx.config.runners.iter().filter(|r| r.kind == "cargo").flat_map(|r| &r.roots).collect();
        for (workspace, wanted) in by_workspace {
            let Ok(meta) = self.workspace_meta(&wanted[0]) else { continue };
            let mut args: Vec<String> =
                ["test", "--no-run", "--keep-going", "--message-format=json", "--manifest-path"].map(String::from).to_vec();
            args.push(workspace.join("Cargo.toml").to_string_lossy().into_owned());
            let mut packages = Vec::new();
            for root in all_roots.iter().filter(|r| super::workspace_meta::workspace_of(self, r) == workspace) {
                let manifest = self.ctx.evaluator.top().join(root).join("Cargo.toml");
                let name = meta["packages"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|p| p["manifest_path"].as_str().map(std::path::Path::new) == Some(manifest.as_path()))
                    .and_then(|p| p["name"].as_str());
                if let Some(name) = name {
                    args.push("-p".into());
                    args.push(name.to_string());
                    packages.push((name.to_string(), root.to_string()));
                }
            }
            let output = std::process::Command::new(cargo()).args(&args).current_dir(self.ctx.evaluator.top()).output();
            let Ok(output) = output else { continue };
            let out = String::from_utf8_lossy(&output.stdout);
            let built: Vec<String> = wanted.iter().filter(|root| has_test_artifact(self, root, &out)).cloned().collect();
            if store_builds(self, &built, &out).is_err() || !output.status.success() {
                continue;
            }
            if let Some(doctests) = super::list_doctests::list_doctests(&workspace, &packages, &meta, self.ctx.evaluator.top()) {
                let mut builds = self.builds.lock().unwrap_or_else(|e| e.into_inner());
                for (root, names) in doctests {
                    if let Some(build) = builds.get_mut(&root) {
                        build.doctests = Some(names);
                    }
                }
            }
        }
    }
}

/// Whether cargo's JSON `out` holds a test binary of the package at `root`.
fn has_test_artifact(runner: &Cargo, root: &str, out: &str) -> bool {
    let wanted = runner.ctx.evaluator.top().join(root).join("Cargo.toml");
    out.lines().filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok()).any(|m| {
        m["reason"] == "compiler-artifact"
            && m["profile"]["test"] == true
            && m["manifest_path"].as_str().map(PathBuf::from) == Some(wanted.clone())
    })
}

/// Records, for each of `roots`, the test binaries cargo's JSON `out` reports for it and its compilation graph.
fn store_builds(runner: &Cargo, roots: &[String], out: &str) -> Result<(), String> {
    for root in roots {
        let build = build_of(runner, root, out)?;
        runner.builds.lock().unwrap_or_else(|e| e.into_inner()).insert(root.to_string(), build);
    }
    Ok(())
}

fn build_of(runner: &Cargo, root: &str, out: &str) -> Result<CargoBuild, String> {
    let workspace = super::workspace_meta::workspace_of(runner, root);
    let (graph, has_lib) = cargo_graph(runner, root)?;
    let mut build = CargoBuild { workspace, has_lib, graph, ..CargoBuild::default() };
    let wanted = runner.ctx.evaluator.top().join(root).join("Cargo.toml");
    for line in out.lines() {
        let Ok(m) = serde_json::from_str::<serde_json::Value>(line) else { continue };
        let ours = m["manifest_path"].as_str().map(PathBuf::from) == Some(wanted.clone());
        if ours {
            if let Some(rows) = super::library::library_rows(&m, &build.workspace, runner.ctx.evaluator)? {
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
