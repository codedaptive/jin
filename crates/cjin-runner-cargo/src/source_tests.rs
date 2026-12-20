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
    fn top(&self) -> &Path { Path::new("/nonexistent-amk-source") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "fixed") }
    fn current(&self, row: &Row) -> String { row.hash.clone() }
    fn list_rows(&self, _: &str) -> Vec<Row> { vec![] }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: vec![], untracked: vec![], outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> { None }
}

struct Disk;

impl RowSource for Disk {
    fn top(&self) -> &Path { Path::new(env!("CARGO_MANIFEST_DIR")) }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "fixed") }
    fn current(&self, row: &Row) -> String {
        if row.kind == cjin_rows::WT {
            return std::fs::read(self.top().join(&row.name)).map(|bytes| cjin_rows::blob_id(&bytes))
                .unwrap_or_else(|_| row.hash.clone());
        }
        row.hash.clone()
    }
    fn list_rows(&self, _: &str) -> Vec<Row> { vec![] }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: vec![], untracked: vec![], outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> { None }
}

#[test]
fn a_level_only_listing_answers_stored_file_not_file_of_or_module() {
    let config = JinConfig::default();
    let tracer = tracer_fake::Fake::new([]);
    let tracked = BTreeSet::from(["src/holder.rs".into()]);
    let ctx = Execution { config: &config, tracked: &tracked, evaluator: &Disk, state: Path::new("/nonexistent-amk-source/state"),
        tracer: &tracer, tools: None, events: None };
    let store = Memory::default();
    let bytes = std::fs::read(Disk.top().join("src/holder.rs")).unwrap();
    store.save_build_reads("placed:src", "listing", &[
        Row::new("place", "r:src/unit/x::t", "src/holder.rs"),
        Row::new("module", "src/holder.rs", ""),
        Row::new("bare", "src/holder.rs", crate::bare_blob::bare_blob(&bytes)),
        Row::new(cjin_rows::WT, "src/holder.rs", "before-the-level-edit"),
    ]).unwrap();
    store.save_build_reads("placed:src", "key", &[Row::new("key", "listing", "")]).unwrap();
    let runner = Cargo::new(ctx).with_build_reads(&store);
    let cargo = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["src".into()], program: None };
    let case = TestCase::parse("r:src/unit/x::t", &cargo).unwrap();
    assert_eq!(runner.stored_file_of(&case).unwrap().as_deref(), Some("src/holder.rs"));
    assert!(!runner.is_test_module("src/holder.rs"));
    assert_eq!(runner.file_of(&case).unwrap(), "src/src/");
    assert_eq!(runner.holder_of(&case).as_deref(), Some("src/holder.rs"));
}

#[test]
fn test_file_without_a_placement_is_its_target() {
    let config = JinConfig::default();
    let tracer = tracer_fake::Fake::new([]);
    let tracked: BTreeSet<String> = ["a/src/m.rs".to_string(), "a/tests/suite.rs".to_string()].into();
    let ctx = Execution { config: &config, tracked: &tracked, evaluator: &Source, state: Path::new("/nonexistent-amk-source/state"),
        tracer: &tracer, tools: None, events: None };
    let runner = Cargo::new(ctx);
    let cargo = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
    for (id, file) in [
        ("r:a/unit/a::m::t", "a/src/"),
        ("r:a/test/suite::more::t", "a/tests/"),
    ] {
        let case = TestCase::parse(id, &cargo).unwrap();
        assert_eq!(runner.test_file(&case).unwrap(), file, "{id}");
    }
}
