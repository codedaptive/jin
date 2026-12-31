// codechi:test zut
use crate::Cargo;
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource};
use cjin_runner::Runner;
use cjin_store::BuildReads;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use store_memory::Memory;

struct Source;

impl RowSource for Source {
    fn top(&self) -> &Path { Path::new(env!("CARGO_MANIFEST_DIR")) }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "fixed") }
    fn current(&self, _: &Row) -> String { "now".into() }
    fn list_rows(&self, _: &str) -> Vec<Row> { vec![] }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: vec![], untracked: vec![], outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { None }
}

pub(super) fn after_edit(new_id: &str, new_file: &str, check: impl FnOnce(&Cargo<'_>, &TestCase)) {
    let config = JinConfig::default();
    let tracer = tracer_fake::Fake::new([]);
    let tracked = BTreeSet::from(["a/src/m.rs".into(), "a/src/n.rs".into()]);
    let ctx = Execution { config: &config, tracked: &tracked, evaluator: &Source, state: Path::new("/nonexistent-amk-placement/state"),
        tracer: &tracer, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let store = Memory::default();
    let id = "r:a/unit/a::t";
    store.save_build_reads("placed:a", "key", &[Row::new("key", "new", ""), Row::new("key", "old", "")]).unwrap();
    for (key, test, file) in [("new", new_id, new_file), ("old", id, "a/src/m.rs")] {
        store.save_build_reads("placed:a", key, &[Row::new("place", test, file), Row::new(cjin_rows::WT, file, "then")]).unwrap();
    }
    let runner = Cargo::new(ctx).with_build_reads(&store);
    let cargo = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
    check(&runner, &TestCase::parse(id, &cargo).unwrap());
}

#[test]
fn stored_file_of_rejects_placements_after_an_edit() {
    after_edit("r:a/unit/a::t", "a/src/n.rs", |runner, case| {
        assert_eq!(runner.stored_file_of(case).unwrap(), None);
    });
}

#[test]
fn stored_file_of_uses_only_known_files() {
    let config = JinConfig::default();
    let tracer = tracer_fake::Fake::new([]);
    let tracked = BTreeSet::from(["a/src/m.rs".into(), "src/lib.rs".into()]);
    let ctx = Execution { config: &config, tracked: &tracked, evaluator: &Source, state: Path::new("/nonexistent-amk-placement/state"),
        tracer: &tracer, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let store = Memory::default();
    store.save_build_reads("placed:a", "key", &[Row::new("key", "listing", "")]).unwrap();
    store.save_build_reads("placed:a", "listing", &[
        Row::new("place", "r:a/unit/a::known", "a/src/m.rs"),
        Row::new("place", "r:a/unit/a::folder", "a/src/"),
    ]).unwrap();
    let runner = Cargo::new(ctx).with_build_reads(&store);
    runner.placed.lock().unwrap().insert("r:a/unit/a::target".into(), "a/src/".into());
    let cargo = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into(), "src".into()], program: None };
    assert!(Source.top().join("src/source.rs").is_file());
    for (id, expected) in [
        ("r:a/unit/a::known", Some("a/src/m.rs")),
        ("r:a/unit/a::folder", None),
        ("r:a/unit/a::target", None),
        ("r:a/unit/a::missing", None),
        ("r:a/doc/lib::src\\m.rs - example (line 3)", Some("a/src/m.rs")),
        ("r:a/doc/lib::a/src/m.rs - example (line 4)", Some("a/src/m.rs")),
        ("r:a/doc/lib::src/gone.rs - example (line 5)", None),
        ("r:src/doc/lib::lib.rs - example (line 6)", Some("src/lib.rs")),
        ("r:src/doc/lib::source.rs - example (line 7)", None),
    ] {
        let case = TestCase::parse(id, &cargo).unwrap();
        assert_eq!(runner.stored_file_of(&case).unwrap().as_deref(), expected, "{id}");
    }
}
