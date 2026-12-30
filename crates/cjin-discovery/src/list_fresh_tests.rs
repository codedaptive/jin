use crate::discover_picked_staging_tests::Listing;
use crate::list_fresh::list_fresh;
use crate::uncollected_look::UncollectedLook;
use crate::{MissingStore, Refused};
use cjin_cases::RunnerConfig;
use cjin_rows::{ReadRows, Row, RowSource, RunEvidence, LIST, WT};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};
use store_memory::Memory;

struct Folders;

impl RowSource for Folders {
    fn list_rows(&self, root: &str) -> Vec<Row> {
        assert_eq!(root, "a");
        vec![Row::new(LIST, "a/sub", "walk"), Row::new(LIST, "also", "other"), Row::new(WT, "a/file", "file")]
    }
    fn now(&self, kind: &str, name: &str) -> Row {
        assert_eq!((kind, name), (LIST, "a"));
        Row::new(LIST, "a", "before")
    }
    fn top(&self) -> &Path { unreachable!() }
    fn private(&self, _: &Path) -> bool { unreachable!() }
    fn declared_outside(&self, _: &Path) -> bool { unreachable!() }
    fn forget(&self) { unreachable!() }
    fn current(&self, _: &Row) -> String { unreachable!() }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&RunEvidence>) -> Option<String> { unreachable!() }
}

#[test]
fn listing_drafts_the_root_and_only_walked_folders_below_it_with_trace_and_build_reads() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory).with_settlement(&memory).with_listing_rows(&Folders);
    let tool = Listing { failed: false, empty_reads: false, listed: Cell::new(0), taken: Cell::new(0) };
    let runner = RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None };
    let look = UncollectedLook {
        root: "a", runner: &runner, source: "py:a", db: &store, current: &|_| "v1".into(), picked: &|_| false,
    };
    list_fresh(&look, None, &tool, &mut Refused::default(), &mut vec![], &mut vec![]).unwrap();
    assert_eq!(store.take_listing_draft("py:a").unwrap().reads, [
        Row::new(WT, "a/input", "v1"), Row::new(WT, "a/build-input", "v2"),
        Row::new(LIST, "a/sub", "walk"), Row::new(LIST, "a", "before"),
    ]);
}

#[test]
fn a_root_that_already_failed_drafts_a_timed_attempt_without_asking_the_tool() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory).with_settlement(&memory);
    let tool = Listing { failed: false, empty_reads: false, listed: Cell::new(0), taken: Cell::new(0) };
    let runner = RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None };
    let look = UncollectedLook {
        root: "a", runner: &runner, source: "py:a", db: &store, current: &|_| "v1".into(), picked: &|_| false,
    };
    let (mut refused, mut tests, mut relisted) = (Refused::default(), Vec::new(), Vec::new());
    let before = Instant::now();
    let answer = list_fresh(&look, Some("1:root failed"), &tool, &mut refused, &mut tests, &mut relisted).unwrap();
    assert_eq!(answer, Some((vec![], vec![])));
    assert_eq!(tool.listed.get(), 0);
    assert!(relisted.is_empty());
    let attempt = store.take_listing_draft("py:a").unwrap();
    assert!(before <= attempt.started.1 && attempt.started.1 <= attempt.ended_monotonic);
    assert_eq!(attempt.reads, [Row::new(WT, "a/build-input", "v2")]);
}
