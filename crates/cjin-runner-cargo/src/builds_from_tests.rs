// codechi:test zut
use crate::Cargo;
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource};
use cjin_runner::Runner;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use store_memory::Memory;

struct Source(Option<&'static str>);

impl RowSource for Source {
    fn top(&self) -> &Path { Path::new("/nonexistent-builds-from") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, path: &Path) -> bool { path == Path::new("/.cargo/config.toml") }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "fixed") }
    fn current(&self, row: &Row) -> String {
        if self.0 == Some(row.name.as_str()) { "changed".into() } else { row.hash.clone() }
    }
    fn list_rows(&self, _: &str) -> Vec<Row> { vec![] }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: vec![], untracked: vec![], outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { None }
}

fn builds_from(id: &str, file: &str, changed: Option<&'static str>, with_store: bool, fresh: bool, lock_tracked: bool, expected: Option<bool>) {
    let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into(), "ws/a".into()], program: None };
    let jin = JinConfig { runners: vec![config.clone()], ..Default::default() };
    let tracked: BTreeSet<String> = if lock_tracked { ["Cargo.lock".to_owned()].into() } else { BTreeSet::new() };
    let source = Source(changed);
    let tracer = tracer_fake::Fake::new([]);
    let store = Memory::default();
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &source, state: Path::new("/nonexistent-builds-from/state"),
        tracer: &tracer, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let runner = Cargo::new(ctx);
    let runner = if with_store { runner.with_build_reads(&store) } else { runner };
    runner.keep_built_from("a", "test/it", &[
        Row::new("wt", "a/tests/it.rs", "fixed"),
        Row::new("wt", "shared/path_mod.rs", "fixed"),
        Row::new("out", "/outside/dependency.rs", "fixed"),
    ]);
    runner.keep_built_from("a", "test/other", &[Row::new("wt", "a/tests/other.rs", "fixed")]);
    runner.keep_built_from("a", "test/locked", &[
        Row::new("wt", "a/tests/locked.rs", "fixed"), Row::new("wt", "Cargo.lock", "fixed"),
    ]);
    runner.keep_built_from("a", "bin/tool", &[Row::new("wt", "a/src/bin/tool.rs", "fixed")]);
    runner.keep_built_from("ws/a", "test/old", &[
        Row::new("wt", "ws/a/tests/old.rs", "fixed"), Row::new("wt", "ws/a/Cargo.toml", "fixed"),
        Row::new("wt", "Cargo.toml", "fixed"), Row::new("wt", ".cargo/config.toml", "fixed"),
    ]);
    runner.keep_built_from("ws/a", "test/new", &[
        Row::new("wt", "ws/a/tests/new.rs", "fixed"), Row::new("wt", "ws/a/Cargo.toml", "fixed"),
        Row::new("wt", "ws/Cargo.toml", "fixed"), Row::new("wt", "Cargo.toml", "fixed"),
        Row::new("wt", ".cargo/config.toml", "fixed"),
    ]);
    let case = TestCase::parse(id, &config).unwrap();
    let fresh_runner = Cargo::new(ctx).with_build_reads(&store);
    let runner = if fresh { &fresh_runner } else { &runner };
    assert_eq!(Runner::builds_from(runner, &case, file), expected);
}

macro_rules! rows {
    (@tracked $tracked:expr) => { &[$tracked][..] };
    (@tracked) => { &[false, true][..] };
    ($( $name:ident: ($id:expr, $file:expr, $changed:expr, $store:expr, $fresh:expr, $expected:expr $(, $tracked:expr)?) ),+ $(,)?) => {
        $(#[test] fn $name() {
            for &lock_tracked in rows!(@tracked $($tracked)?) {
                builds_from($id, $file, $changed, $store, $fresh, lock_tracked, $expected);
            }
        })+
    };
}

rows! {
    changed_tracked_lock_built_from: ("r:a/test/locked::t", "a/tests/locked.rs", Some("Cargo.lock"), true, false, Some(true), true),
    changed_tracked_lock_unrelated: ("r:a/test/locked::t", "a/tests/other.rs", Some("Cargo.lock"), true, false, Some(false), true),
    changed_untracked_lock: ("r:a/test/locked::t", "a/tests/locked.rs", Some("Cargo.lock"), true, false, None, false),
    inside: ("r:a/test/it::t", "a/tests/it.rs", None, true, false, Some(true)),
    path_module: ("r:a/test/it::t", "shared/path_mod.rs", None, true, false, Some(true)),
    sibling: ("r:a/test/it::t", "a/tests/other.rs", None, true, false, Some(false)),
    never_built: ("r:a/test/never::t", "a/tests/it.rs", None, true, false, None),
    stale: ("r:a/test/it::t", "a/tests/it.rs", Some("a/tests/it.rs"), true, false, None),
    absolute: ("r:a/test/it::t", "/outside/dependency.rs", None, true, false, Some(true)),
    absolute_unrecorded: ("r:a/test/it::t", "/outside/other.rs", None, true, false, None),
    bin_fallback: ("r:a/unit/tool::m::t", "a/src/bin/tool.rs", None, true, false, Some(true)),
    no_store: ("r:a/test/it::t", "a/tests/it.rs", None, false, false, None),
    fresh_runner: ("r:a/test/it::t", "a/tests/it.rs", None, true, true, Some(true)),
    old_result_package_manifest: ("r:a/test/it::t", "a/Cargo.toml", None, true, false, Some(true)),
    old_result_top_manifest: ("r:a/test/it::t", "Cargo.toml", None, true, false, Some(true)),
    old_result_config: ("r:a/test/it::t", ".cargo/config.toml", None, true, false, Some(true)),
    old_result_legacy_config: ("r:a/test/it::t", ".cargo/config", None, true, false, Some(true)),
    old_result_manifest_outside_chain: ("r:a/test/it::t", "b/Cargo.toml", None, true, false, Some(false)),
    old_result_lock_file: ("r:a/test/it::t", "Cargo.lock", None, true, false, Some(false)),
    old_result_with_package_rows_workspace_manifest: ("r:ws/a/test/old::t", "ws/Cargo.toml", None, true, false, Some(true)),
    old_result_with_package_rows_legacy_config: ("r:ws/a/test/old::t", ".cargo/config", None, true, false, Some(true)),
    old_result_with_package_rows_source: ("r:ws/a/test/old::t", "ws/a/src/lib.rs", None, true, false, Some(false)),
    new_result_workspace_manifest: ("r:ws/a/test/new::t", "ws/Cargo.toml", None, true, false, Some(true)),
    new_result_unrecorded_config: ("r:ws/a/test/new::t", ".cargo/config", None, true, false, Some(false)),
    old_result_declared_outside_config: ("r:a/test/it::t", "/.cargo/config.toml", None, true, false, Some(true)),
    old_result_undeclared_outside_config: ("r:a/test/it::t", "/.cargo/config", None, true, false, None),
    new_result_lacking_declared_outside_config: ("r:ws/a/test/new::t", "/.cargo/config.toml", None, true, false, Some(true)),
    new_result_undeclared_outside_config: ("r:ws/a/test/new::t", "/.cargo/config", None, true, false, None),
    new_result_manifest_outside_chain: ("r:ws/a/test/new::t", "ws/b/Cargo.toml", None, true, false, Some(false)),
}
