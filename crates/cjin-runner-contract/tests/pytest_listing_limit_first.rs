// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;

use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner};
use cjin_runner_pytest::Pytest;
use cjin_tracer::{Traced, Tracer};
use std::{ffi::OsStr, path::Path, time::{Duration, Instant}};

struct Limit { request: bool, deadline: Instant }

impl Tracer for Limit {
    fn trace(&self, _: &OsStr, _: &[String], _: &Path, _: &[String], _: &[(String, String)], _: Duration,
        _: Option<&Path>) -> Traced {
        if self.request {
            cjin_runner::request_stop();
        }
        Traced { over_limit: Some(self.deadline), code: Some(0), seen: Some(Instant::now()), ..Default::default() }
    }
}

#[test]
fn listing_limit_wins_before_a_later_stop() {
    fixture::fixture("pytest", &[], |ctx| {
        for (name, request) in [("without a stop", false), ("with a later stop", true)] {
            let tracer = Limit { request, deadline: Instant::now() - Duration::from_secs(1) };
            let before = cjin_runner::runs_ended();
            let error = Pytest::new(Execution { tracer: &tracer, ..ctx })
                .list(&ctx.config.runners[0], "sample").err().expect(name);
            match error {
                ListingError::Pending { message, faults, stop: None, unkept: None, tracer_reason: None, .. } => {
                    let [met]: [_; 1] = faults.try_into().unwrap();
                    assert_eq!(met.met, tracer.deadline, "{name}");
                    assert_eq!(message, met.cause, "{name}");
                    assert_eq!(met.fault.reason, "listing-timeout", "{name}");
                    assert_eq!(met.cause, "Listing sample was stopped at the 360 s deadline, with every process it started.", "{name}");
                }
                other => panic!("{name}: {other:?}"),
            }
            assert_eq!(cjin_runner::runs_ended(), before, "{name}");
        }
    });
}
