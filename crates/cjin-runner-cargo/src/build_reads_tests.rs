// codechi:test zut
use crate::Cargo;
use cjin_cases::JinConfig;
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource, WT};
use cjin_store::BuildReads;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use store_memory::Memory;

struct Source;

impl RowSource for Source {
    fn top(&self) -> &Path { Path::new("/repo") }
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

#[test]
fn invocation_reads_take_precedence_without_writing_the_store() {
    let store = Memory::default();
    let visible = BTreeSet::new();
    let ctx = Execution {
        config: &JinConfig::default(), tracked: &visible, evaluator: &Source, state: Path::new("/repo/state"),
        tracer: &tracer_fake::Fake::new([]), tools: None, events: None,
    };
    let runner = Cargo::new(ctx, &visible).with_build_reads(&store);
    store.save_build_reads("unit", "a", &[Row::new(WT, "lib.rs", "old")]).unwrap();
    store.save_build_reads("unit", "b", &[Row::new(WT, "main.rs", "saved")]).unwrap();
    runner.unkept.lock().unwrap().insert(("unit".into(), "a".into()), vec![Row::new(WT, "local", "new")]);
    for (unit, hash, expected) in [
        ("unit", "a", Some(vec![Row::new(WT, "local", "new")])),
        ("unit", "b", Some(vec![Row::new(WT, "main.rs", "saved")])),
        ("other", "a", None),
    ] {
        assert_eq!(runner.build_reads(unit, hash).unwrap(), expected, "{unit}/{hash}");
    }
    assert_eq!(store.build_reads("unit", "a").unwrap(), Some(vec![Row::new(WT, "lib.rs", "old")]));
}
