// codechi:test zut
use super::{KEY, PLACE};
use crate::Cargo;
use cjin_cases::JinConfig;
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource};
use cjin_store::BuildReads;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use store_memory::Memory;

struct Source;

impl RowSource for Source {
    fn top(&self) -> &Path { Path::new("/nonexistent-amk-placement") }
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

const ID: &str = "r:a/unit/a::x_tests::t";
const FILE: &str = "a/src/x_tests.rs";

fn with_runner(store: &Memory, body: impl FnOnce(&Cargo)) {
    let config = JinConfig::default();
    let tracer = tracer_fake::Fake::new([]);
    let tracked: BTreeSet<String> = [FILE.to_string()].into();
    let ctx = Execution { config: &config, tracked: &tracked, evaluator: &Source, state: Path::new("/nonexistent-amk-placement/state"),
        tracer: &tracer, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    body(&Cargo::new(ctx).with_build_reads(store));
}

fn listed(store: &Memory, placed: Option<&str>) {
    with_runner(store, |runner| {
        if let Some(file) = placed {
            runner.placed.lock().unwrap().insert(ID.into(), file.into());
        }
        runner.keep_places("a", &[ID.into()], &[Row::new("wt", "a/src/lib.rs", "h")]).unwrap();
    });
}

fn kept(store: &Memory) -> Option<String> {
    let mut answer = None;
    with_runner(store, |runner| answer = runner.kept_place("a", ID).unwrap());
    answer
}

#[test]
fn kept_places_keep_only_a_file_ting_placed() {
    let unit = Cargo::placements_unit("a");
    let key = cjin_rows::registration_key(&[Row::new("wt", "a/src/lib.rs", "h")]);

    let store = Memory::default();
    listed(&store, Some("a/src/"));
    let rows = store.build_reads(&unit, &key).unwrap().unwrap();
    assert!(!rows.iter().any(|r| r.kind == PLACE), "a target-wide placement was written: {rows:?}");
    assert_eq!(kept(&store), None, "a target-wide placement answered");

    let store = Memory::default();
    store.save_build_reads(&unit, &key, &[Row::new(PLACE, ID, "a/src/"), Row::new("wt", "a/src/lib.rs", "h")]).unwrap();
    store.save_build_reads(&unit, KEY, &[Row::new(KEY, &key, "")]).unwrap();
    assert_eq!(kept(&store), None, "an old stored target-wide placement was loaded");

    let store = Memory::default();
    listed(&store, Some("a/src/"));
    listed(&store, Some(FILE));
    assert_eq!(kept(&store).as_deref(), Some(FILE), "a placement Ting made later was not kept");
}
