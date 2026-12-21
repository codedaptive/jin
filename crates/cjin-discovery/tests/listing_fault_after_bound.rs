// codechi:test zut
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::discover_all;
use cjin_runner::{Discovery, ListingCall, ListingError, RunError, Runner, TestRun};
use std::sync::atomic::{AtomicUsize, Ordering};
use store_memory::Memory;

const ERROR: &str = "4:a listing could not run: swift is not installed.\ntool fault: tool-missing; slower path: install swift";

struct Fake(AtomicUsize);

impl Runner for Fake {
    fn list(&self, call: &ListingCall) -> Result<Discovery, ListingError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        assert_eq!(call.root, "a");
        cjin_runner::bound_invocation(std::time::Instant::now());
        Err(ListingError::Fatal(ERROR.into()))
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        unreachable!()
    }

    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> {
        Ok(None)
    }
}

#[test]
fn listing_fault_after_bound_stays_a_fault() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let runner = Fake(AtomicUsize::new(0));
    let result = discover_all(&configs, &Default::default(), &|_| &runner, &|_, _| {}, &|_| "1".into(), &|_| "1".into(), &db, std::time::Duration::from_secs(360));
    assert!(result.is_ok(), "expected discovery to preserve the fault, got {result:?}");
    assert_eq!(runner.0.load(Ordering::SeqCst), 1);
    let (_, _, _, refused) = result.unwrap();
    assert_eq!(refused.faulted, [("s:a".to_string(), ERROR[2..].to_string())]);
    let (source, text) = refused.stopped.unwrap();
    assert_eq!(source, "s:b");
    assert!(text.contains("s:b"), "{text}");
    assert!(!text.contains("s:a"), "{text}");
}
