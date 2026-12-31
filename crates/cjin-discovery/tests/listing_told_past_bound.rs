// codechi:test zut
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::discover_all;
use cjin_runner::{Discovery, ListingCall, ListingError, RunError, Runner, TestRun};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;
use store_memory::Memory;

struct Fake(AtomicUsize);

impl Runner for Fake {
    fn list(&self, _: &ListingCall) -> Result<Discovery, ListingError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(Discovery { tests: vec![], ignored: vec![], rows: vec![], needs_features: vec![], needs_features_folders: Default::default() })
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        unreachable!()
    }

    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> {
        Ok(None)
    }
}

#[test]
fn rework3_told_stop_takes_precedence_over_a_passed_bound() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let runner = Fake(AtomicUsize::new(0));
    cjin_runner::bound_invocation(Instant::now());
    cjin_runner::request_stop();
    let result = discover_all(&configs, &Default::default(), &|_| &runner, &|_, _| {}, &|_| "1".into(), &|_| "1".into(), &db, std::time::Duration::from_secs(360));
    assert!(result.is_ok(), "expected discovery to preserve the stop, got {result:?}");
    assert_eq!(runner.0.load(Ordering::SeqCst), 0);
    let (_, _, _, refused) = result.unwrap();
    let (source, text) = refused.stopped.unwrap();
    assert_eq!(source, "s:a");
    assert!(cjin_runner::ended_by_stop(&text), "{text}");
    assert!(!text.contains("--within"), "{text}");
}
