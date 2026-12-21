// codechi:test zut
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::discover_all;
use cjin_runner::{Discovery, ListingCall, ListingError, RunError, Runner, TestRun};
use cjin_store::Inventories;
use std::sync::atomic::{AtomicUsize, Ordering};
use store_memory::Memory;

struct Fake(AtomicUsize);

impl Runner for Fake {
    fn list(&self, _: &ListingCall) -> Result<Discovery, ListingError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        cjin_runner::request_stop();
        Ok(Discovery { tests: vec!["s:a/x".into()], ignored: vec![], rows: vec![], needs_features: vec![], needs_features_folders: Default::default() })
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        unreachable!()
    }

    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> {
        Ok(None)
    }
}

#[test]
fn told_stop_after_a_successful_listing_discards_it() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let runner = Fake(AtomicUsize::new(0));
    let result = discover_all(&configs, &Default::default(), &|_| &runner, &|_, _| {}, &|_| "1".into(), &|_| "1".into(), &db, std::time::Duration::from_secs(360));
    assert!(result.is_ok(), "expected discovery to preserve the stop, got {result:?}");
    assert_eq!(runner.0.load(Ordering::SeqCst), 1);
    let (tests, relisted, _, refused) = result.unwrap();
    assert_eq!(refused.stopped, Some(("s:a".into(), cjin_runner::told_to_stop("s:a listing"))));
    assert!(db.inventories_of("s:a").unwrap().is_empty());
    assert!(relisted.is_empty());
    assert!(!tests.iter().any(|test| test.id == "s:a/x"));
}
