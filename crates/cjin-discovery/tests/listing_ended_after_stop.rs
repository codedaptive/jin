// codechi:test zit
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::{discover_picked, MissingStore};
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, StopKind, TestRun};
use cjin_store::Inventories;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use store_memory::Memory;

struct Stop(AtomicUsize);

impl Runner for Stop {
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        cjin_runner::request_stop();
        Err(ListingError::Pending {
            message: cjin_runner::told_to_stop("s:a listing"),
            stop: Some(StopKind::Ended),
            tracer_reason: None,
            tests: vec![],
            faults: vec![],
            unkept: None,
        })
    }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { Ok(None) }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
}

#[test]
fn listing_ended_after_told_records_the_stop() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let runner = Stop(AtomicUsize::new(0));
    let (tests, relisted, _, refused) = discover_picked(
        &configs, &configs, &|_| &runner, &|_| {}, &|_| "1".into(), &MissingStore::new(&db), &|_| false,
    ).unwrap();
    assert_eq!(refused.stopped, Some(("s:a".into(), "s:a listing was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.".into(), StopKind::Ended)));
    assert!(relisted.is_empty());
    assert!(tests.is_empty());
    assert!(db.inventories_of("s:a").unwrap().is_empty());
    assert_eq!(runner.0.load(Ordering::SeqCst), 1);
}
