// codechi:test zut
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::discover_all;
use cjin_runner::{Discovery, ListingCall, ListingError, RunError, Runner, TestRun};
use store_memory::Memory;

struct Fake;

impl Runner for Fake {
    fn list(&self, call: &ListingCall) -> Result<Discovery, ListingError> {
        assert_eq!(call.root, "a");
        Err(ListingError::Pending {
            message: "trace failed\nno events\nlisting incomplete".into(), tracer_fault: true, tests: vec![],
        })
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        unreachable!()
    }

    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> {
        Ok(None)
    }
}

#[test]
fn listing_tracer_fault_keeps_the_diagnosis_separate() {
    let configs = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None }];
    let (_, _, _, refused) = discover_all(
        &configs, &Default::default(), &|_| &Fake, &|_, _| {}, &|_| "1".into(), &|_| "1".into(), &Memory::default(), std::time::Duration::from_secs(360),
    ).unwrap();
    assert_eq!(refused.traced, [("py:a".into(), "trace failed\nno events\nlisting incomplete".into())]);
    assert!(refused.broken.is_empty());
    assert!(refused.faulted.is_empty());
}
