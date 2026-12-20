// codechi:test zut
use crate::Cargo;
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource};
use cjin_runner::Runner;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::SystemTime;
use store_memory::Memory;

struct Source {
    changed: Mutex<Option<&'static str>>,
    calls: AtomicUsize,
}

impl RowSource for Source {
    fn top(&self) -> &Path { Path::new("/nonexistent-builds-from") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "fixed") }
    fn current(&self, row: &Row) -> String {
        self.calls.fetch_add(1, Ordering::Relaxed);
        if *self.changed.lock().unwrap() == Some(row.name.as_str()) { "changed".into() } else { row.hash.clone() }
    }
    fn list_rows(&self, _: &str) -> Vec<Row> { vec![] }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: vec![], untracked: vec![], outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> { None }
}

fn builds_from(id: &str, file: &str, changed: Option<&'static str>, with_store: bool, fresh: bool, expected: Option<bool>) {
    let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
    let jin = JinConfig { runners: vec![config.clone()], ..Default::default() };
    let tracked = BTreeSet::new();
    let source = Source { changed: Mutex::new(changed), calls: AtomicUsize::new(0) };
    let tracer = tracer_fake::Fake::new([]);
    let store = Memory::default();
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &source, state: Path::new("/nonexistent-builds-from/state"),
        tracer: &tracer, tools: None, events: None };
    let runner = Cargo::new(ctx);
    let runner = if with_store { runner.with_build_reads(&store) } else { runner };
    runner.keep_built_from("a", "test/it", &[
        Row::new("wt", "a/tests/it.rs", "fixed"),
        Row::new("wt", "shared/path_mod.rs", "fixed"),
        Row::new("out", "/outside/dependency.rs", "fixed"),
    ]);
    runner.keep_built_from("a", "test/other", &[Row::new("wt", "a/tests/other.rs", "fixed")]);
    runner.keep_built_from("a", "bin/tool", &[Row::new("wt", "a/src/bin/tool.rs", "fixed")]);
    let case = TestCase::parse(id, &config).unwrap();
    let fresh_runner = Cargo::new(ctx).with_build_reads(&store);
    let runner = if fresh { &fresh_runner } else { &runner };
    assert_eq!(Runner::builds_from(runner, &case, file), expected);
}

macro_rules! rows {
    ($( $name:ident: ($id:expr, $file:expr, $changed:expr, $store:expr, $fresh:expr, $expected:expr) ),+ $(,)?) => {
        $(#[test] fn $name() { builds_from($id, $file, $changed, $store, $fresh, $expected); })+
    };
}

rows! {
    inside: ("r:a/test/it::t", "a/tests/it.rs", None, true, false, Some(true)),
    path_module: ("r:a/test/it::t", "shared/path_mod.rs", None, true, false, Some(true)),
    sibling: ("r:a/test/it::t", "a/tests/other.rs", None, true, false, Some(false)),
    never_built: ("r:a/test/never::t", "a/tests/it.rs", None, true, false, None),
    stale: ("r:a/test/it::t", "a/tests/it.rs", Some("a/tests/it.rs"), true, false, None),
    absolute: ("r:a/test/it::t", "/outside/dependency.rs", None, true, false, None),
    bin_fallback: ("r:a/unit/tool::m::t", "a/src/bin/tool.rs", None, true, false, Some(true)),
    no_store: ("r:a/test/it::t", "a/tests/it.rs", None, false, false, None),
    fresh_runner: ("r:a/test/it::t", "a/tests/it.rs", None, true, true, Some(true)),
}

#[test]
fn one_target_is_checked_once_for_many_tests_and_files() {
    let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
    let jin = JinConfig { runners: vec![config.clone()], ..Default::default() };
    let tracked = BTreeSet::new();
    let source = Source { changed: Mutex::new(None), calls: AtomicUsize::new(0) };
    let tracer = tracer_fake::Fake::new([]);
    let store = Memory::default();
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &source, state: Path::new("/nonexistent-builds-from/state"),
        tracer: &tracer, tools: None, events: None };
    let runner = Cargo::new(ctx).with_build_reads(&store);
    let rows: Vec<_> = (0..2000).map(|i| Row::new("wt", format!("a/tests/f{i}.rs"), "fixed")).collect();
    runner.keep_built_from("a", "test/it", &rows);
    for i in 0..200 {
        let case = TestCase::parse(&format!("r:a/test/it::t{i}"), &config).unwrap();
        for (file, expected) in [
            ("a/tests/f0.rs", Some(true)),
            ("a/tests/f1000.rs", Some(true)),
            ("a/tests/f1999.rs", Some(true)),
            ("a/tests/f2000.rs", Some(false)),
            ("b/src/lib.rs", Some(false)),
        ] {
            assert_eq!(Runner::builds_from(&runner, &case, file), expected, "t{i}: {file}");
        }
    }
    let calls = source.calls.load(Ordering::Relaxed);
    assert!(calls <= 2000, "current called {calls} times");
}

#[test]
fn an_epoch_bump_renews_the_answer() {
    let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
    let jin = JinConfig { runners: vec![config.clone()], ..Default::default() };
    let tracked = BTreeSet::new();
    let source = Source { changed: Mutex::new(None), calls: AtomicUsize::new(0) };
    let tracer = tracer_fake::Fake::new([]);
    let store = Memory::default();
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &source, state: Path::new("/nonexistent-builds-from/state"),
        tracer: &tracer, tools: None, events: None };
    let runner = Cargo::new(ctx).with_build_reads(&store);
    let case = TestCase::parse("r:a/test/it::t", &config).unwrap();
    runner.keep_built_from("a", "test/it", &[Row::new("wt", "a/tests/it.rs", "fixed")]);
    assert_eq!(Runner::builds_from(&runner, &case, "a/tests/it.rs"), Some(true));

    *source.changed.lock().unwrap() = Some("a/tests/it.rs");
    assert!(Runner::run_file(&runner, &[]).is_err());
    assert_eq!(Runner::builds_from(&runner, &case, "a/tests/it.rs"), None);

    runner.keep_built_from("a", "test/it", &[Row::new("wt", "a/tests/new.rs", "fixed")]);
    assert_eq!(Runner::builds_from(&runner, &case, "a/tests/new.rs"), Some(true));
    assert_eq!(Runner::builds_from(&runner, &case, "a/tests/it.rs"), Some(false));
}
