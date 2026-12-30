// codechi:test zit
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource};
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use cjin_store::BuildReads;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Source(PathBuf);

impl RowSource for Source {
    fn top(&self) -> &Path { &self.0 }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, &self.current(&Row::new(kind, name, ""))) }
    fn current(&self, row: &Row) -> String {
        match row.kind.as_str() {
            "wt" => cjin_rows::blob_id(&std::fs::read(self.0.join(&row.name)).unwrap()),
            "body" => cjin_rows::declaration_free_hash(&std::fs::read(self.0.join(&row.name)).unwrap()),
            _ => row.hash.clone(),
        }
    }
    fn list_rows(&self, _: &str) -> Vec<Row> { vec![] }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: vec![], untracked: vec![], outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { None }
}

#[test]
fn stored_file_accepts_declaration_only_edits() {
    let original = b"// codechi:test zut\n#[test] fn t() {}\n";
    let file = "a/src/x_tests.rs";
    let id = "r:a/unit/a::x_tests::t";
    for (case, changed, expected) in [
        ("changed declaration", "// codechi:test zit\n#[test] fn t() {}\n", Some(file)),
        ("removed declaration", "#[test] fn t() {}\n", Some(file)),
        ("changed body", "// codechi:test zit\n#[test] fn t() { assert!(false); }\n", None),
    ] {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("a/src")).unwrap();
        std::fs::write(dir.path().join(file), original).unwrap();
        let store = store_memory::Memory::default();
        let wt = Row::new("wt", file, &cjin_rows::blob_id(original));
        let key = cjin_rows::registration_key(std::slice::from_ref(&wt));
        store.save_build_reads("placed:a", "key", &[Row::new("key", &key, "")]).unwrap();
        store.save_build_reads("placed:a", &key, &[
            Row::new("place", id, file), wt,
            Row::new("body", file, &cjin_rows::declaration_free_hash(original)),
        ]).unwrap();
        std::fs::write(dir.path().join(file), changed).unwrap();
        let config = JinConfig { runners: vec![RunnerConfig {
            name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None,
        }], ..Default::default() };
        let tracked = [file.to_owned()].into();
        let source = Source(dir.path().to_path_buf());
        let tracer = tracer_fake::Fake::new([]);
        let state = dir.path().join("state");
        let ctx = Execution { config: &config, tracked: &tracked, evaluator: &source, state: &state,
            tracer: &tracer, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
        let runner = Cargo::new(ctx).with_build_reads(&store);
        let test = TestCase::parse(id, &config.runners[0]).unwrap();
        assert_eq!(runner.stored_file_of(&test).unwrap().as_deref(), expected, "{case}");
    }
}
