// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;

use cjin_execution::Execution;
use cjin_runner::{ListingCall, ListingError, Runner};
use cjin_runner_pytest::Pytest;
use std::time::{Duration, Instant};
use tracer_fake::Fake;

#[test]
fn list_reports_invocation_bound_when_listing_times_out() {
    cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(60));
    fixture::fixture("pytest", &[], |ctx| {
        let fake = Fake::new([cjin_tracer::Traced {
            code: None, over_limit: true, why: "passed its deadline".into(), ..Default::default()
        }]);
        let config = &ctx.config.runners[0];
        let error = Pytest::new(Execution { tracer: &fake, ..ctx }).list(&ListingCall { runner: config, root: "sample", end: Instant::now() + Duration::from_secs(3600) }).err().expect("listing should fail");
        let message = match error {
            ListingError::Pending { message, .. } | ListingError::Fatal(message) => message,
        };
        assert!(message.contains("Listing sample was stopped at the bound"), "{message}");
        assert!(!message.contains("failed ("), "{message}");
        assert!(!message.starts_with("4:"), "{message}");
        assert_eq!(message, "Listing sample was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.");
    });
}
