// codechi:test zit
use cjin_cases::{RunnerConfig, TestCase};
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, StopKind, TestRun};
use std::path::Path;
use store_memory::Memory;

struct Stop;
impl Runner for Stop {
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        cjin_runner::request_stop();
        Err(ListingError::Fatal("4:tool fault: listing-timeout; slower path: run it again".into()))
    }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { Ok(None) }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
}

#[test]
fn told_stop_overrides_listing_timeout_fault() {
    let configs = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None }];
    let (_, _, _, refused) = cjin_discovery::discover_picked(
        &configs, &|_| &Stop, &|_| {}, &|_| "1".into(), &Memory::default(), &|_| false,
    ).unwrap();
    assert_eq!(refused.stopped, Some(("py:a".into(), "py:a listing was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.".into(), StopKind::Ended)));
    assert!(refused.faulted.is_empty());
    assert_eq!(refused.fatal, None);
}
