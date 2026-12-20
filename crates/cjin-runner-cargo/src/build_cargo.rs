
use super::cargo_graph::{cargo_graph, Compilation};

use super::rows_from_dep_info::rows_from_dep_info;
use super::{package_of::package_of, Cargo, CargoBuild};
use cjin_rows::WT;
use std::path::{Path, PathBuf};

pub(super) fn build_cargo(runner: &Cargo, root: &str, reason: &str) -> Result<CargoBuild, String> {
    runner.prebuild_roots([root.to_owned()].into(), reason);
    runner.builds.lock().unwrap_or_else(|e| e.into_inner()).get(root).cloned()
        .unwrap_or_else(|| Err(format!("{root}: cargo built no test target")))
}

impl Cargo<'_> {
    pub fn prebuild_cargo(&self, roots: &[String]) {
        self.prebuild_roots(roots.iter().cloned().collect(), "listing-timeout");
    }

    pub(super) fn prebuild_roots(&self, roots: std::collections::BTreeSet<String>, reason: &str) {
        let mut by_workspace: std::collections::BTreeMap<PathBuf, Vec<String>> = std::collections::BTreeMap::new();
        for root in roots {
            if self.builds.lock().unwrap_or_else(|e| e.into_inner()).contains_key(&root) {
                continue;
            }
            by_workspace.entry(super::workspace_meta::workspace_of(self, &root)).or_default().push(root);
        }
        for (workspace, wanted) in by_workspace {
            if let Err(error) = self.build_workspace(&workspace, &wanted, reason) {
                let mut builds = self.builds.lock().unwrap_or_else(|e| e.into_inner());
                for root in wanted {
                    builds.insert(root, Err(error.clone()));
                }
            }
        }
    }

    pub(super) fn build_workspace(&self, workspace: &std::path::Path, wanted: &[String], reason: &str) -> Result<(), String> {
        let mut meta = self.workspace_meta(&wanted[0])?;
        meta = self.hold_target(&wanted[0], meta)?;
        if self.reads.is_some() {
            self.fill_target(workspace, Path::new(meta["target_directory"].as_str().ok_or("missing target directory")?))?;
        }
        let mut packages = Vec::new();
        let mut ids = Vec::new();
        for root in wanted {
            let manifest = self.ctx.evaluator.top().join(root).join("Cargo.toml");
            if let Some((name, id)) = package_of(&meta, &manifest) {
                packages.push((name.to_string(), root.to_string()));
                ids.push(id.to_string());
            }
        }
        if ids.is_empty() {
            return Err(format!("{}: no package of the workspace has its manifest there", wanted.join(", ")));
        }
        let (out, unobserved, untracked) = self.compile(workspace, &meta, &ids, reason)?;
        let target = PathBuf::from(meta["target_directory"].as_str().ok_or("missing target directory")?);
        if self.reads.is_some() {
            self.place_cache(workspace, &target);
        }
        let compiled = super::compiled_inputs::compiled_inputs(&out, workspace, &target, &meta, self.ctx.evaluator, self.ctx.tracked)?;
        self.compiled.lock().unwrap_or_else(|e| e.into_inner()).extend(compiled);
        self.outputs.lock().unwrap_or_else(|e| e.into_inner()).collect(self, workspace, &meta, &out, wanted, &unobserved)?;
        let mut docs = if self.listing_only { None } else { super::list_doctests::list_doctests(workspace, &packages, &meta, self.ctx.evaluator.top()) };
        for root in wanted {
            let mut build = build_of(self, root, &out)?;
            build.untracked = untracked.for_root(&self.ctx.evaluator.top().join(root).join("Cargo.toml"));
            build.doctests = docs.as_mut().and_then(|docs| docs.remove(root));
            self.builds.lock().unwrap_or_else(|e| e.into_inner()).insert(root.clone(), Ok(build));
        }
        Ok(())
    }
}

fn build_of(runner: &Cargo, root: &str, out: &str) -> Result<CargoBuild, String> {
    let workspace = super::workspace_meta::workspace_of(runner, root);
    let (graph, has_lib) = cargo_graph(runner, root, Compilation::Harness, None)?;
    let meta = runner.workspace_meta(root)?;
    let target_dir = PathBuf::from(meta["target_directory"].as_str().ok_or("missing target directory")?);
    let mut build = CargoBuild { workspace, target_dir, has_lib, graph, ..CargoBuild::default() };
    let wanted = runner.ctx.evaluator.top().join(root).join("Cargo.toml");
    (build.off, build.needs_features) = meta["packages"].as_array().into_iter().flatten()
        .find(|p| p["manifest_path"].as_str().map(Path::new) == Some(wanted.as_path()))
        .map(super::off_by_default::off_by_default).unwrap_or_default();
    build.targets = meta["packages"].as_array().into_iter().flatten()
        .find(|p| p["manifest_path"].as_str().map(Path::new) == Some(wanted.as_path()))
        .map(super::package_targets::package_targets).unwrap_or_default();
    for line in out.lines() {
        let Ok(m) = serde_json::from_str::<serde_json::Value>(line) else { continue };
        let ours = m["manifest_path"].as_str().map(PathBuf::from) == Some(wanted.clone());
        if ours {
            super::library::library_rows(&m, &mut build, runner.ctx.evaluator, runner.ctx.tracked)?;
        }
        let is_test = m["reason"] == "compiler-artifact" && m["profile"]["test"] == true && ours;
        let (Some(exe), Some(name)) = (m["executable"].as_str(), m["target"]["name"].as_str()) else { continue };
        let Some(kind) = harness_kind(&m["target"]) else { continue };
        if build.off.contains(&format!("{kind}/{name}")) {
            continue;
        }
        if is_test {
            build.binaries.insert(format!("{kind}/{name}"), PathBuf::from(exe));
        } else if ours && kind == "bin" && m["reason"] == "compiler-artifact" {
            let info = Path::new(exe).with_extension("d");
            if let Ok(Some(read)) = rows_from_dep_info(&info, &build.workspace, &build.target_dir, runner.ctx.evaluator, runner.ctx.tracked) {
                build.normal.insert(format!("bin/{name}"), read.into_iter().filter(|r| r.kind == WT).map(|r| r.name).collect());
            }
        }
    }
    if let Some(name) = &build.library_target {
        let read = build.library.iter().filter(|r| r.kind == WT).map(|r| r.name.clone()).collect();
        build.normal.insert(format!("unit/{name}"), read);
    }
    super::library::separate_profiles(&mut build, runner.ctx.evaluator, runner.ctx.tracked)?;
    Ok(build)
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
