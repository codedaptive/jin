use crate::discover_picked_staging_tests::Listing;
use crate::list_fresh::list_fresh;
use crate::uncollected_look::UncollectedLook;
use crate::{MissingStore, Refused};
use cjin_cases::RunnerConfig;
use cjin_rows::{Row, WT};
use std::cell::Cell;
use std::time::Instant;
use store_memory::Memory;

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
