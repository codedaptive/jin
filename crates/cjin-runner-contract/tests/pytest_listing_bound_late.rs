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
    cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(330));
    fixture::fixture("pytest", &[], |ctx| {
        let fake = Fake::new([cjin_tracer::Traced {
            code: None, over_limit: true, why: "passed its deadline".into(), ..Default::default()
        }]);
        let config = &ctx.config.runners[0];
        let error = Pytest::new(Execution { tracer: &fake, ..ctx }).list(config, "sample").err().expect("listing should fail");
        let message = match error {
            ListingError::Pending { message, .. } | ListingError::Fatal(message) => message,
        };
        assert!(message.contains("Listing sample failed (passed its deadline)"), "{message}");
        assert!(!message.contains("was stopped at the bound"), "{message}");
    });
}
