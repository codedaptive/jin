// codechi:test zit
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::{discover_picked, met_before_stop, MissingStore};
use cjin_runner::{Chain, Discovery, ListingError, MetFault, RunError, Runner, StopKind, TestRun};
use std::path::Path;
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use store_memory::Memory;

static DEADLINE: OnceLock<Instant> = OnceLock::new();

struct Fake {
    fault: MetFault,
}

impl Runner for Fake {
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        Err(ListingError::Pending {
            message: "listing failed".into(),
            tests: vec![],
            tracer_reason: None,
            faults: vec![self.fault.clone()],
            stop: Some(StopKind::Bound),
            unkept: None,
        })
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { Ok(None) }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
}

fn check_discover_picked(after: bool, expected: bool) {
    let deadline = *DEADLINE.get_or_init(|| {
        let end = Instant::now() + Duration::from_secs(3600);
        cjin_runner::bound_invocation(end);
        end
    });
    let met = if after { deadline + Duration::from_secs(1) } else { Instant::now() };
    let fault = MetFault::new("swift", "list", "failed", "tool-missing", met);
    let runner = Fake { fault: fault.clone() };
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into()], program: None }];
    let (_, _, _, refused) = discover_picked(
        &configs, &configs, &|_| &runner, &|_| {}, &|_| "1".into(), &MissingStore::new(&Memory::default()), &|_| false,
    ).unwrap();
    assert_eq!(refused.stopped.as_ref().map(|(_, _, kind)| *kind), Some(StopKind::Bound));
    assert_eq!(refused.stopped_at, Some(deadline));
    assert_eq!(refused.met_faults, vec![fault]);
    for fault in &refused.met_faults {
        assert_eq!(met_before_stop(fault.met, refused.stopped_at), expected);
    }
}

macro_rules! cases {
    ($($name:ident: $after:expr, $expected:expr);+ $(;)?) => {
        $(#[test] fn $name() { check_discover_picked($after, $expected); })+
    };
}

cases! {
    fault_before_bound: false, true;
    fault_after_bound: true, false;
}
