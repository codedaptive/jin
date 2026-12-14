//! The cargo runner and the compilation records it reuses.
mod artifacts;
mod build_files;
mod snapshot;
mod candidates;
mod products;
mod rebuild;
mod provenance;
mod compilation;
mod selection;
mod build_cargo;
mod cargo_build;
mod cargo_graph;
mod cargo_list;
mod doctest;
mod library;
mod list_doctests;
mod rows_from_dep_info;
mod run_command;
mod validated_copy;
mod workspace_meta;
use build_cargo::{build_cargo, cargo};
use cargo_build::CargoBuild;
use cargo_list::cargo_list;
use cjin_cases::{RunnerConfig, TestCase, TestKind};
use cjin_execution::{begin, execute, Command, Execution};
use cjin_rows::{Row, DECL, WT};
use cjin_runner::{Discovery, RunError, Runner, TestRun};
use rows_from_dep_info::rows_from_dep_info;
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use validated_copy::{toolchain_env, validated_copy};
/// Built binaries and workspace metadata live for one invocation.
pub struct Cargo<'a> {
    ctx: Execution<'a>,
    visible: &'a BTreeSet<String>,
    reads: Option<&'a dyn cjin_store::BuildReads>,
    outputs: Mutex<artifacts::Artifacts>,
    builds: Mutex<HashMap<String, Result<CargoBuild, String>>>,
    metadata: Mutex<HashMap<PathBuf, Arc<serde_json::Value>>>,
}
impl<'a> Cargo<'a> {
    /// Starts with empty build and metadata caches.
    pub fn new(ctx: Execution<'a>, visible: &'a BTreeSet<String>) -> Self {
        Self { ctx, visible, reads: None, outputs: Mutex::default(), builds: Mutex::default(), metadata: Mutex::default() }
    }
    /// Use the repository's compilation evidence for harnesses and products alike.
    pub fn with_build_reads(mut self, reads: &'a dyn cjin_store::BuildReads) -> Self {
        self.reads = Some(reads);
        self
    }
}
impl Runner for Cargo<'_> {
    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, String> {
        let ctx = &self.ctx;
        let build = build_cargo(self, root)?;
        let mut tests = Vec::new();
        let mut ignored = Vec::new();
        let mut rows = build.graph.clone();
        rows.extend(build.library.iter().cloned());
        for (target, binary) in &build.binaries {
            rows.extend(self.outputs.lock().unwrap_or_else(|e| e.into_inner()).harness(self, binary)?);
            for (name, skip) in cargo_list(binary, &ctx.evaluator.top().join(root))? {
                let id = format!("{}:{root}/{target}::{name}", runner.name);
                if skip {
                    ignored.push(id)
                } else {
                    tests.push(id)
                }
            }
            rows.extend(rows_from_dep_info(&binary.with_extension("d"), &build.workspace, &build.target_dir, ctx.evaluator)?);
        }
        if build.has_lib {
            let names = build.doc_names(ctx.evaluator.top(), root)?;
            tests.extend(names.iter().map(|name| format!("{}:{root}/doc/lib::{name}", runner.name)));
        }
        rows.extend(build_level_rows(ctx, root));
        rows.extend(ctx.evaluator.list_rows(root));
        Ok(Discovery { rows, tests, ignored })
    }

    fn run(&self, case: &TestCase) -> Result<TestRun, RunError> {
        let ctx = &self.ctx;
        let started = begin(ctx);
        let TestKind::Cargo { root, kind, target, name } = &case.kind else {
            return Err(format!("{} is not a cargo test", case.id).into());
        };
        ctx.config.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?;
        let mut rows = Vec::new();
        let mut graph = None;
        let known = self.reads.map(|s| s.programs(&case.id)).transpose()?.unwrap_or_default();
        self.prepare(root, &known)?;
        let build = build_cargo(self, root)?;
        let mut members = build.graph.clone();
        if kind != "unit" || build.library_target.as_ref() != Some(target) {
            members.extend(build.library.iter().cloned());
        }
        if !members.is_empty() {
            graph = Some((format!("cargo:{root}"), members));
        }
        rows.extend(build_level_rows(ctx, root));
        let (program, args, cwd, env) = if kind == "doc" {
            let manifest = ctx.evaluator.top().join(root).join("Cargo.toml").to_string_lossy().into_owned();
            let mut args = ["test", "--doc", "--manifest-path", &manifest, "--"].map(String::from).to_vec();
            args.extend(doctest::selector(&build.doc_names(ctx.evaluator.top(), root)?, name)?);
            (cargo(), args, ctx.evaluator.top().to_owned(), doctest::environment(&build))
        } else {
            let binary =
                build.binaries.get(&format!("{kind}/{target}")).ok_or_else(|| format!("{root} has no {kind} target {target}"))?;
            rows.extend(self.outputs.lock().unwrap_or_else(|e| e.into_inner()).harness(self, binary)?);
            let compiled = rows_from_dep_info(&binary.with_extension("d"), &build.workspace, &build.target_dir, ctx.evaluator)?;
            let built = std::fs::metadata(binary).and_then(|m| m.modified()).map_err(|e| format!("{}: {e}", binary.display()))?;
            if let Some(file) = ctx.evaluator.changed_since(&compiled, built) {
                let why = format!("{file} changed after {} was built. Prove again when nothing is editing the tree.", case.id);
                return Err(RunError::Pending { message: why, fault: None, tracer_fault: false, tree_changed: true });
            }
            rows.extend(compiled);
            let copy = validated_copy(ctx, binary)?;
            self.outputs.lock().unwrap_or_else(|e| e.into_inner()).copy(binary, &copy)?;
            let dir = ctx.evaluator.top().join(root);
            let env = vec![("CARGO_MANIFEST_DIR".to_string(), dir.to_string_lossy().into_owned())];
            let args = vec![name.clone(), "--exact".into(), "--test-threads=1".into()];
            (copy.to_string_lossy().into_owned(), args, dir, env)
        };
        self.run_prepared(case, started, Command { program, args, cwd, env, rows, graph }, known)
    }
}
/// The rows every cargo test of `root` shares: its manifest, the workspace manifest, the lock file, the toolchain
/// pin, cargo's configuration, rustc's version and the platform.
fn build_level_rows(ctx: &Execution<'_>, root: &str) -> Vec<Row> {
    let mut rows: Vec<Row> = [
        format!("{root}/Cargo.toml"),
        "Cargo.toml".into(),
        "Cargo.lock".into(),
        "rust-toolchain.toml".into(),
        "rust-toolchain".into(),
        ".cargo/config.toml".into(),
        ".cargo/config".into(),
    ]
    .iter()
    .map(|f| ctx.evaluator.now(WT, f))
    .collect();
    rows.push(ctx.evaluator.now(DECL, "version:rustc -vV"));
    rows.extend(rebuild::FLAGS.iter().map(|key| ctx.evaluator.now(cjin_rows::ENV, key)));
    rows.push(ctx.evaluator.now(DECL, "platform"));
    rows
}
