// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;

use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner, StopKind};
use cjin_runner_pytest::Pytest;
use cjin_tracer::Traced;
use std::time::Instant;
use tracer_fake::Fake;

#[test]
fn a_pytest_listing_after_the_bound_and_then_a_stop_is_ended_by_the_bound() {
    cjin_runner::bound_invocation(Instant::now());
    cjin_runner::request_stop();
    fixture::fixture("pytest", &[], |ctx| {
        for (label, refused) in [("refused before launch", true), ("told during the run", false)] {
            let fake = Fake::new([Traced { code: None, told: true, refused, ..Default::default() }]);
            let error = Pytest::new(Execution { tracer: &fake, ..ctx }).list(&ctx.config.runners[0], "sample")
                .err().expect("listing should fail");
            let ListingError::Pending { message, stop, .. } = error else { panic!("{label}: {error:?}") };
            assert_eq!(stop, Some(StopKind::Bound), "{label}: {message}");
            assert_eq!(message, "Listing sample was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.", "{label}");
        }
    });
}
