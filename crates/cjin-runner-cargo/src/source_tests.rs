// codechi:test zut
use crate::Cargo;
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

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
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: vec![], untracked: vec![], outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { None }
}

#[test]
fn test_file_without_a_placement_is_its_target() {
    let config = JinConfig::default();
    let tracer = tracer_fake::Fake::new([]);
    let tracked: BTreeSet<String> = ["a/src/m.rs".to_string(), "a/tests/suite.rs".to_string()].into();
    let ctx = Execution { config: &config, tracked: &tracked, evaluator: &Source, state: Path::new("/nonexistent-amk-source/state"),
        tracer: &tracer, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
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
