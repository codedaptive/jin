// codechi:test zit
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::{discover_picked, MissingStore};
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, StopKind, TestRun};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use store_memory::Memory;

struct Fake(AtomicUsize);

impl Runner for Fake {
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(Discovery { ..Discovery::default() })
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
fn listing_past_the_bound_lists_nothing_and_stops_at_the_first_root() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into(), "b".into(), "c".into()], program: None }];
    let runner = Fake(AtomicUsize::new(0));
    cjin_runner::bound_invocation(std::time::Instant::now());
    let result = discover_picked(&configs, &configs, &|_| &runner, &|_| {}, &|_| "1".into(), &MissingStore::new(&db), &|_| false);
    assert_eq!(runner.0.load(Ordering::SeqCst), 0);
    assert!(result.is_ok(), "expected discovery to preserve the stop, got {result:?}");
    let (_, _, _, refused) = result.unwrap();
    assert_eq!(refused.failed, ["s:a"]);
    let stop = "a listing was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    assert_eq!(refused.stopped, Some(("s:a".to_string(), stop.to_string(), StopKind::Bound)));
}
