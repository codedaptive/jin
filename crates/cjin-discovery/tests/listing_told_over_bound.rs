// codechi:test zit
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::discover_picked;
use cjin_runner::{Chain, Discovery, ListingError, MetFault, RunError, Runner, StopKind, TestRun};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;
use store_memory::Memory;

struct Fake(AtomicUsize, MetFault);

impl Runner for Fake {
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        cjin_runner::bound_invocation(Instant::now());
        cjin_runner::request_stop();
        Err(ListingError::Pending { fault: Some(self.1.clone()),
            message: "swift listing was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.".into(),
            tracer_fault: false,
            tests: vec![],
            stop: Some(StopKind::Bound),
        })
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
fn told_stop_takes_precedence_over_bound_listing() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let fault = MetFault::new("pytest", "collect", "failed", "tool-missing", Instant::now());
    let runner = Fake(AtomicUsize::new(0), fault.clone());
    let result = discover_picked(&configs, &|_| &runner, &|_| {}, &|_| "1".into(), &db, &|_| false);
    assert!(result.is_ok(), "expected discovery to preserve the stop, got {result:?}");
    assert_eq!(runner.0.load(Ordering::SeqCst), 1);
    let (_, _, _, refused) = result.unwrap();
    assert_eq!(refused.stopped, Some(("s:a".into(), cjin_runner::told_to_stop("s:a listing"), StopKind::Ended)));
    assert!(!refused.stopped.as_ref().unwrap().1.contains("--within"));
    assert!(refused.faulted.is_empty());
    assert_eq!(refused.met_faults, vec![fault]);
    assert_eq!(refused.messages, ["s:a: s:a listing was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."]);
}
