// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;
mod faults_left;

use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner};
use cjin_runner_pytest::Pytest;
use cjin_tracer::{StartFault, Traced, Tracer};
use std::{ffi::OsStr, path::Path, time::{Duration, Instant}};

struct MissingAfterBound(Instant);

impl Tracer for MissingAfterBound {
    fn trace(&self, _: &OsStr, _: &[String], _: &Path, _: &[String], _: &[(String, String)], _: Duration,
        _: Option<&Path>) -> Traced {
        std::thread::sleep(self.0.saturating_duration_since(Instant::now()));
        Traced {
            not_installed: true,
            why: "python3 is not installed".into(),
            fault: Some(StartFault { reason: "tool-missing".into(), cause: "not installed".into(), met: Instant::now() }),
            ..Default::default()
        }
    }
}

#[test]
fn faults_left_after_a_pytest_listing_attaches_its_fault() {
    fixture::fixture("pytest", &[], |ctx| {
        let bound = Instant::now() + Duration::from_millis(500);
        let tracer = MissingAfterBound(bound + Duration::from_millis(100));
        let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
        faults_left::check(&runner, None);
        cjin_runner::bound_invocation(bound);
        let error = runner.list(&ctx.config.runners[0], "sample").err().unwrap();
        let returned = Instant::now();
        let ListingError::Pending { message, stop, faults, .. } = error else {
            panic!("the cut listing did not carry its fault")
        };
        let [fault]: [_; 1] = faults.try_into().unwrap();
        assert_eq!(stop, Some(cjin_runner::StopKind::Bound), "{message}");
        assert_eq!(fault.fault.reason, "tool-missing");
        assert!((bound..=returned).contains(&fault.met));
        faults_left::check(&runner, None);
    });
}
