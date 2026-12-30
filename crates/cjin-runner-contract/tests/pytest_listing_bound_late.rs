// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;

use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner};
use cjin_runner_pytest::Pytest;
use std::time::{Duration, Instant};
use tracer_fake::Fake;

#[test]
fn list_reports_own_build_limit_when_invocation_bound_is_later() {
    cjin_runner::set_limits(Duration::from_secs(30), Duration::from_secs(120));
    let start = Instant::now();
    let deadline = start + Duration::from_secs(120);
    cjin_runner::bound_invocation(start + Duration::from_secs(330));
    fixture::fixture("pytest", &[], |ctx| {
        let fake = Fake::new([cjin_tracer::Traced {
            code: None, over_limit: Some(deadline), seen: Some(start + Duration::from_secs(400)),
            why: "passed its deadline".into(), ..Default::default()
        }]);
        let config = &ctx.config.runners[0];
        let error = Pytest::new(Execution { tracer: &fake, ..ctx }).list(config, "sample").err().expect("listing should fail");
        let ListingError::Pending { message, faults, stop: None, unkept: None, tracer_reason: None, .. } = error else {
            panic!("{error:?}");
        };
        let [met]: [_; 1] = faults.try_into().unwrap();
        assert_eq!(met.met, deadline);
        assert_eq!(message, met.cause);
        assert_eq!(met.fault.reason, "listing-timeout");
        assert_eq!(met.cause, "Listing sample was stopped at the 120 s deadline, with every process it started.");
        assert!(!message.contains("was stopped at the bound"), "{message}");
    });
}
