use super::cargo_graph::{cargo_graph, Compilation};
use super::{dep_rows, package_of::package_of, Cargo, CargoBuild, DepRows};
use cjin_rows::WT;
use cjin_cases::ToolFault;
use cjin_runner::MetFault;
use std::{ffi::OsString, path::{Path, PathBuf}, time::Instant};

pub(super) fn build_cargo(runner: &Cargo, root: &str, reason: &str, records: Option<&mut cjin_runner::BuildRecords>) -> Result<CargoBuild, cjin_runner::StepFault> {
    let purpose = if records.is_none() { crate::BuildFor::Listing(root) } else { crate::BuildFor::Run };
    let built = runner.prebuild_roots([root.to_owned()].into(), reason, purpose);
    if let Some(records) = records { super::append_builds::append_builds(records, built); }
    runner.builds.lock().unwrap_or_else(|e| e.into_inner()).get(root).cloned()
        .unwrap_or_else(|| Err(MetFault {
            met: Instant::now(), fault: ToolFault::internal(), cause: format!("{root}: cargo built no test target"),
        }.into()))
}

impl Cargo<'_> {
    pub fn prebuild_cargo(&self, roots: &[String]) {
        self.prebuild_roots(roots.iter().cloned().collect(), "listing-timeout", crate::BuildFor::Prebuild);
    }

    pub(super) fn build_workspace(&self, workspace: &std::path::Path, wanted: &[String], reason: &str, for_listing: bool) -> Result<cjin_runner::BuildRecords, cjin_runner::StepFault> {
        self.unpend_cache(workspace);
        if self.store.read_only {
            self.workspace_meta(&wanted[0])
                .inspect_err(|_| self.carry_meta_fault(&wanted[0], &super::fault_key::fault_key(workspace)))?;
            return Err(super::needs_build::needs_build(&wanted.join(", ")).into());
        }
        let mut meta = self.workspace_meta(&wanted[0])?;
        meta = self.hold_target(&wanted[0], meta)?;
        let target = target_directory(&meta)?;
        if self.reads.is_some() {
            self.fill_target(workspace, &target)?;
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
            return Err(MetFault {
                met: Instant::now(),
                fault: ToolFault::new("no-package", "add the package's Cargo.toml at the root or remove the root from the runner's roots in jin.toml"),
                cause: format!("{}: no package of the workspace has its manifest there", wanted.join(", ")),
            }.into());
        }
        let manifest = self.ctx.evaluator.top().join(&wanted[0]).join("Cargo.toml");
        let (out, untracked, evidence, records) = self.compile(workspace, &manifest.to_string_lossy(), &meta, &ids,
            reason, (wanted, for_listing))?;
        let compiled = super::compiled_inputs::compiled_inputs(&out, workspace, &target, &meta, self.ctx.evaluator, self.ctx.tracked)?;
        self.compiled.lock().unwrap_or_else(|e| e.into_inner()).extend(compiled);
        self.outputs.lock().unwrap_or_else(|e| e.into_inner()).collect(self, workspace, &meta, &out, wanted)?;
        let (mut docs, docs_built_without_error) = if self.listing_only {
            (None, true)
        } else {
            super::list_doctests::list_doctests(workspace, &manifest, &packages, &meta, self)?
        };
        let mut ready = Vec::with_capacity(wanted.len());
        for root in wanted {
            let mut build = build_of(self, root, &out)?;
            build.untracked = untracked.for_root(&self.ctx.evaluator.top().join(root).join("Cargo.toml"));
            build.doctests = docs.as_mut().and_then(|docs| docs.remove(root));
            ready.push((root.clone(), Ok(build)));
        }
        {
            let mut builds = self.builds.lock().unwrap_or_else(|e| e.into_inner());
            let mut held = self.build_evidence.lock().unwrap_or_else(|e| e.into_inner());
            held.publish_listing(wanted, for_listing, evidence.as_ref());
            builds.extend(ready);
        }
        if docs_built_without_error && self.reads.is_some() {
            self.pend_cache(workspace, target);
        }
        Ok(records)
    }
}

fn target_directory(meta: &serde_json::Value) -> Result<PathBuf, MetFault> {
    meta["target_directory"].as_str().map(PathBuf::from).ok_or_else(|| MetFault {
        met: Instant::now(), fault: ToolFault::internal(), cause: "missing target directory".into(),
    })
}

fn build_of(runner: &Cargo, root: &str, out: &str) -> Result<CargoBuild, cjin_runner::StepFault> {
    let workspace = runner.workspace_of(root)?;
    let meta = runner.workspace_meta(root)?;
    let (graph, has_lib) = cargo_graph(runner, &meta, root, Compilation::Harness, None)?;
    let target_dir = target_directory(&meta)?;
    let mut build = CargoBuild { workspace, target_dir, has_lib, graph, ..CargoBuild::default() };
    let wanted = runner.ctx.evaluator.top().join(root).join("Cargo.toml");
    build.off = meta["packages"].as_array().into_iter().flatten()
        .find(|p| p["manifest_path"].as_str().map(Path::new) == Some(wanted.as_path()))
        .map(super::off_by_default::off_by_default).unwrap_or_default();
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
            if let DepRows::Read(read) = dep_rows(&[info], &build.workspace, &build.target_dir, runner.ctx.evaluator, runner.ctx.tracked) {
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

pub(super) fn cargo() -> OsString {
    super::cargo_program::cargo_program(cfg!(windows), std::env::var_os("CARGO"), |key| std::env::var(key).ok(), Path::is_file)
}

#[cfg(test)]
#[path = "build_cargo_tests.rs"]
mod tests;
