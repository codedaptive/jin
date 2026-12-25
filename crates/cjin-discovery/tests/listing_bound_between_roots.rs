// codechi:test zit
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::discover_picked;
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use store_memory::Memory;

struct Fake(AtomicUsize);

impl Runner for Fake {
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(Discovery { tests: vec![], ignored: vec![], rows: vec![] })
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
fn listing_past_the_bound_lists_nothing_and_names_every_root() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into(), "b".into(), "c".into()], program: None }];
    let runner = Fake(AtomicUsize::new(0));
    cjin_runner::bound_invocation(std::time::Instant::now());
    let result = discover_picked(&configs, &|_| &runner, &|_| {}, &|_| "1".into(), &db, &|_| false);
    assert_eq!(runner.0.load(Ordering::SeqCst), 0);
    assert!(result.is_ok(), "expected discovery to preserve the stop, got {result:?}");
    let (_, _, _, refused) = result.unwrap();
    assert_eq!(refused.failed, ["s:a"]);
    let (source, text) = refused.stopped.unwrap();
    assert_eq!(source, "s:a");
    assert!(!text.starts_with("4:"), "{text}");
    assert!(text.contains("stopped at the bound"), "{text}");
    assert!(text.contains("s:a"), "{text}");
    assert!(text.contains("s:b"), "{text}");
    assert!(text.contains("s:c"), "{text}");
}
