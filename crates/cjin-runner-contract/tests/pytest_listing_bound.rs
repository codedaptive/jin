// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;

use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner, StopKind};
use cjin_runner_pytest::Pytest;
use std::time::{Duration, Instant};
use tracer_fake::Fake;

#[test]
fn list_reports_invocation_bound_when_listing_times_out() {
    let bound = Instant::now() + Duration::from_secs(60);
    cjin_runner::bound_invocation(bound);
    fixture::fixture("pytest", &[], |ctx| {
        let fake = Fake::new([cjin_tracer::Traced {
            code: None, over_limit: Some(bound), why: "passed its deadline".into(), ..Default::default()
        }]);
        let config = &ctx.config.runners[0];
        let error = Pytest::new(Execution { tracer: &fake, ..ctx }).list(config, "sample").err().expect("listing should fail");
        let ListingError::Pending { message, stop: Some(StopKind::Bound), .. } = error else {
            panic!("expected a listing pending at the bound, got {error:?}");
        };
        assert!(message.contains("Listing sample was stopped at the bound"), "{message}");
        assert!(!message.contains("failed ("), "{message}");
        assert!(!message.starts_with("4:"), "{message}");
        assert_eq!(message, "Listing sample was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.");
    });
}
