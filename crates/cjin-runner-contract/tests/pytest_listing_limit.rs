// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;

use cjin_execution::Execution;
use cjin_runner::{ListingCall, Runner};
use cjin_runner_pytest::Pytest;
use cjin_tracer::Traced;
use fixture::fixture;
use std::time::{Duration, Instant};
use tracer_fake::Fake;

#[test]
fn listing_uses_the_full_build_limit() {
    cjin_runner::set_limits(Duration::from_secs(30), Duration::from_secs(1200));
    fixture("pytest", &[], |ctx| {
        let tracer = Fake::new([Traced::default()]);
        let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
        let _ = runner.list(&ListingCall { runner: &ctx.config.runners[0], root: "sample", end: Instant::now() + Duration::from_secs(3600) });
        let calls = tracer.calls.lock().unwrap();
        assert_eq!(calls[0].limit, Duration::from_secs(1200));
    });
}
