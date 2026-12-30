// codechi:test zit
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::{discover_picked, MissingStore};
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
        Ok(Discovery { tests: vec!["s:a/x".into()], ..Discovery::default() })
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
fn a_listing_finished_while_told_is_kept() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "s".into(), kind: "pytest".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let runner = Fake(AtomicUsize::new(0));
    let result = discover_picked(&configs, &configs, &|_| &runner, &|_| {}, &|_| "1".into(), &MissingStore::new(&db), &|_| false);
    assert!(result.is_ok(), "expected discovery to preserve the stop, got {result:?}");
    assert_eq!(runner.0.load(Ordering::SeqCst), 1);
    let (tests, relisted, _, refused) = result.unwrap();
    assert_eq!(refused.stopped, Some(("s:b".into(), "s:b listing was not started, because Jin was told to stop; it runs again on the next call.".into(), StopKind::Refused)));
    assert!(!db.inventories_of("s:a").unwrap().is_empty());
    assert_eq!(relisted, ["s:a"]);
    assert!(tests.iter().any(|test| test.id == "s:a/x"));
}
