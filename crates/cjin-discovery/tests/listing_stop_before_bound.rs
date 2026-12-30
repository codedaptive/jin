// codechi:test zit
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::{discover_picked, MissingStore};
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, StopKind, TestRun};
use std::path::Path;
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use store_memory::Memory;

struct Fake {
    at: OnceLock<Instant>,
}

impl Runner for Fake {
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        cjin_runner::request_stop();
        let at = cjin_runner::stop_requested_at().unwrap();
        cjin_runner::bound_invocation(at + Duration::from_secs(3600));
        self.at.set(at).unwrap();
        std::thread::sleep(Duration::from_secs(2));
        Err(ListingError::Pending {
            stop: Some(StopKind::Ended),
            tests: vec![],
            tracer_reason: None,
            faults: vec![],
            message: "listing stopped".into(),
            unkept: None,
        })
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { Ok(None) }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
}

#[test]
fn listing_stop_before_bound_keeps_stop_instant() {
    let runner = Fake { at: OnceLock::new() };
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into()], program: None }];
    let (_, _, _, refused) = discover_picked(
        &configs, &configs, &|_| &runner, &|_| {}, &|_| "1".into(), &MissingStore::new(&Memory::default()), &|_| false,
    ).unwrap();
    let at = *runner.at.get().unwrap();
    let stopped_at = refused.stopped_at.unwrap();
    assert!(stopped_at.max(at) - stopped_at.min(at) < Duration::from_secs(1), "{stopped_at:?} is not the stop instant {at:?}");
}
