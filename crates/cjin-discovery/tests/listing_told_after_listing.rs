// codechi:test zit
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::discover_picked;
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, StopKind, TestRun};
use cjin_store::Inventories;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use store_memory::Memory;

struct Fake(AtomicUsize);

impl Runner for Fake {
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        cjin_runner::request_stop();
        Ok(Discovery { tests: vec!["s:a/x".into()], ignored: vec![], rows: vec![] })
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        unreachable!()
    }

    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> {
        Ok(None)
    }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
}

#[test]
fn told_stop_after_a_successful_listing_discards_it() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let runner = Fake(AtomicUsize::new(0));
    let result = discover_picked(&configs, &|_| &runner, &|_| {}, &|_| "1".into(), &db, &|_| false);
    assert!(result.is_ok(), "expected discovery to preserve the stop, got {result:?}");
    assert_eq!(runner.0.load(Ordering::SeqCst), 1);
    let (tests, relisted, _, refused) = result.unwrap();
    assert_eq!(refused.stopped, Some(("s:a".into(), cjin_runner::told_to_stop("s:a listing"), StopKind::Ended)));
    assert!(db.inventories_of("s:a").unwrap().is_empty());
    assert!(relisted.is_empty());
    assert!(!tests.iter().any(|test| test.id == "s:a/x"));
}
