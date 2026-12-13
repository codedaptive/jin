//! The cargo runner and the compilation records it reuses.
mod build_cargo;
mod cargo_build;
mod cargo_graph;
mod cargo_list;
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
use cjin_runner::{Discovery, Runner, TestRun};
use rows_from_dep_info::rows_from_dep_info;
use std::collections::BTreeSet;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use validated_copy::{toolchain_env, validated_copy};
/// Built binaries and workspace metadata live for one invocation.
pub struct Cargo<'a> {
    ctx: Execution<'a>,
    visible: &'a BTreeSet<String>,
    builds: Mutex<HashMap<String, CargoBuild>>,
    metadata: Mutex<HashMap<PathBuf, Arc<serde_json::Value>>>,
}
impl<'a> Cargo<'a> {
    /// Starts with empty build and metadata caches.
    pub fn new(ctx: Execution<'a>, visible: &'a BTreeSet<String>) -> Self {
        Self { ctx, visible, builds: Mutex::default(), metadata: Mutex::default() }
    }
}
impl Runner for Cargo<'_> {
    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, String> {
        let ctx = &self.ctx;
        let build = build_cargo(self, root)?;
        let mut tests = Vec::new();
        let mut ignored = Vec::new();
        let mut rows = build.graph.clone();
        for (target, binary) in &build.binaries {
            for (name, skip) in cargo_list(binary, &ctx.evaluator.top().join(root))? {
                let id = format!("{}:{root}/{target}::{name}", runner.name);
                if skip {
                    ignored.push(id)
                } else {
                    tests.push(id)
                }
            }
            rows.extend(rows_from_dep_info(&binary.with_extension("d"), &build.workspace, ctx.evaluator)?);
        }
        if let (true, Some(names)) = (build.has_lib, &build.doctests) {
            tests.extend(names.iter().map(|name| format!("{}:{root}/doc/lib::{name}", runner.name)));
        } else if build.has_lib {
            let manifest = ctx.evaluator.top().join(root).join("Cargo.toml");
            let out = run_command::run_command(
                &cargo(),
                &["test", "--doc", "--manifest-path", &manifest.to_string_lossy(), "--", "--list", "--format", "terse"],
                ctx.evaluator.top(),
            )?;
            tests.extend(
                out.lines().filter_map(|l| l.strip_suffix(": test")).map(|name| format!("{}:{root}/doc/lib::{name}", runner.name)),
            );
        }
        rows.extend(build_level_rows(ctx, root));
        rows.extend(ctx.evaluator.list_rows(root));
        Ok(Discovery { rows, tests, ignored })
    }

    fn run(&self, case: &TestCase) -> Result<TestRun, String> {
        let ctx = &self.ctx;
        let started = begin(ctx);
        let TestKind::Cargo { root, kind, target, name } = &case.kind else {
            return Err(format!("{} is not a cargo test", case.id));
        };
        ctx.config.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?;
        let mut rows = Vec::new();
        let mut graph = None;
        let build = build_cargo(self, root)?;
        if !build.graph.is_empty() {
            graph = Some((format!("cargo:{root}"), build.graph.clone()));
        }
        rows.extend(build_level_rows(ctx, root));
        let (program, args, cwd, env) = if kind == "doc" {
            let manifest = ctx.evaluator.top().join(root).join("Cargo.toml").to_string_lossy().into_owned();
            // rustdoc does not match doctest names with --exact; the full name is the filter, and the outcome checks that
            // exactly the named doctest ran.
            let args = ["test", "--doc", "--manifest-path", &manifest, "--", name.as_str()].map(String::from).to_vec();
            (cargo(), args, ctx.evaluator.top().to_owned(), toolchain_env())
        } else {
            let binary =
                build.binaries.get(&format!("{kind}/{target}")).ok_or_else(|| format!("{root} has no {kind} target {target}"))?;
            let compiled = rows_from_dep_info(&binary.with_extension("d"), &build.workspace, ctx.evaluator)?;
            let built = std::fs::metadata(binary).and_then(|m| m.modified()).map_err(|e| format!("{}: {e}", binary.display()))?;
            if let Some(file) = ctx.evaluator.changed_since(&compiled, built) {
                let why = format!("{file} changed after {} was built. Prove again when nothing is editing the tree.", case.id);
                return Ok(TestRun {
                    outcome: "error".into(),
                    why: why.clone(),
                    output: String::new(),
                    duration_ms: 0,
                    rows: Vec::new(),
                    refused: Some(why),
                    group: None,
                });
            }
            rows.extend(compiled);
            let copy = validated_copy(ctx, binary)?;
            let dir = ctx.evaluator.top().join(root);
            let env = vec![("CARGO_MANIFEST_DIR".to_string(), dir.to_string_lossy().into_owned())];
            let args = vec![name.clone(), "--exact".into(), "--test-threads=1".into()];
            (copy.to_string_lossy().into_owned(), args, dir, env)
        };
        execute(ctx, case, started, Command { program, args, cwd, env, rows, graph })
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
    ]
    .iter()
    .map(|f| ctx.evaluator.now(WT, f))
    .collect();
    rows.push(ctx.evaluator.now(DECL, "version:rustc -vV"));
    rows.push(ctx.evaluator.now(DECL, "platform"));
    rows
}
