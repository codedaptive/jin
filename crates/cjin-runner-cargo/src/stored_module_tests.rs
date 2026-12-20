// codechi:test zut
use crate::{bare_blob::bare_blob, Cargo};
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_execution::Execution;
use cjin_rows::{blob_id, ReadRows, Row, RowSource, WT};
use cjin_runner::Runner;
use cjin_store::BuildReads;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use store_memory::Memory;

const FILE: &str = "src/holder.rs";
const BEFORE: &[u8] = b"// codechi:test zut\n#[test] fn t() {}\n";
const EDITED: &[u8] = b"// codechi:test zit\n#[test] fn t() {}\n";

struct Source;

impl RowSource for Source {
    fn top(&self) -> &Path { Path::new("/nonexistent-held-module") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, blob_id(EDITED)) }
    fn current(&self, row: &Row) -> String {
        if row.kind == WT { blob_id(EDITED) } else { row.hash.clone() }
    }
    fn list_rows(&self, _: &str) -> Vec<Row> { vec![] }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: vec![], untracked: vec![], outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> { None }
}

fn listings(modules: &[bool]) -> Memory {
    let store = Memory::default();
    let mut keys = Vec::new();
    for (i, module) in modules.iter().enumerate() {
        let mut rows = vec![
            Row::new("place", "r:src/unit/x::t", FILE),
            Row::new("bare", FILE, bare_blob(EDITED)),
            Row::new(WT, FILE, blob_id(BEFORE)),
        ];
        if *module { rows.push(Row::new("module", FILE, "")); }
        let key = format!("listing{i}");
        store.save_build_reads("placed:src", &key, &rows).unwrap();
        keys.push(Row::new("key", &key, ""));
    }
    store.save_build_reads("placed:src", "key", &keys).unwrap();
    store
}

#[test]
fn stored_is_test_module_answers_the_held_listing_only_for_a_held_placement() {
    let cargo = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["src".into()], program: None };
    let case = TestCase::parse("r:src/unit/x::t", &cargo).unwrap();
    let config = JinConfig { runners: vec![cargo], ..Default::default() };
    let tracer = tracer_fake::Fake::new([]);
    let tracked = BTreeSet::from([FILE.into()]);
    for (file, modules, placement_first, stored, current) in [
        (FILE, &[true][..], true, true, false),
        ("src/other.rs", &[true], true, false, false),
        ("src/a_tests.rs", &[true], true, true, true),
        (FILE, &[false, true], true, false, false),
        ("src/mounted.rs", &[true], true, true, true),
        (FILE, &[true], false, true, false),
    ] {
        let ctx = Execution { config: &config, tracked: &tracked, evaluator: &Source, state: Path::new("/nonexistent-held-module/state"),
            tracer: &tracer, tools: None, events: None };
        let store = listings(modules);
        let runner = Cargo::new(ctx).with_build_reads(&store)
            .with_file_bytes(&|name| (name == FILE).then(|| EDITED.to_vec()));
        runner.modules.lock().unwrap().insert("src/mounted.rs".into());
        let runner: &dyn Runner = &runner;
        if placement_first {
            assert_eq!(runner.stored_file_of(&case).unwrap().as_deref(), Some(FILE));
        }
        assert_eq!(runner.stored_is_test_module(file), stored, "stored: {file} {modules:?} {placement_first}");
        assert_eq!(runner.is_test_module(file), current, "current: {file} {modules:?} {placement_first}");
    }
}
