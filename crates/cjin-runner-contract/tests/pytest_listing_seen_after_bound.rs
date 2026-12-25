// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;

use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner};
use cjin_runner_pytest::Pytest;
use cjin_tracer::{Traced, Tracer};
use std::{ffi::OsStr, path::Path, sync::Mutex, time::{Duration, Instant}};

struct Sleeping {
    wake: Instant,
    reply: Mutex<Option<Traced>>,
}

impl Tracer for Sleeping {
    fn trace(&self, _: &OsStr, _: &[String], _: &Path, _: &[String], _: &[(String, String)], _: Duration,
        _: Option<&Path>) -> Traced {
        std::thread::sleep(self.wake.saturating_duration_since(Instant::now()));
        self.reply.lock().unwrap().take().expect("unexpected command")
    }
}

#[test]
fn a_listing_is_judged_by_when_its_exit_is_seen() {
    fixture::fixture("pytest", &[], |ctx| {
        let bound = Instant::now() + Duration::from_millis(500);
        cjin_runner::bound_invocation(bound);
        for (name, code, wake, expected) in [
            ("failure seen before", 1, Instant::now(), "Listing sample failed (exit 1)"),
            ("complete answer seen after", 5, bound + Duration::from_millis(100),
                "Listing sample was stopped at the bound --within gave this invocation. Give a larger --within, or none."),
        ] {
            let tracer = Sleeping {
                wake,
                reply: Mutex::new(Some(Traced { code: Some(code), ..Default::default() })),
            };
            let config = &ctx.config.runners[0];
            let error = Pytest::new(Execution { tracer: &tracer, ..ctx }).list(config, "sample").err().expect(name);
            let message = match error {
                ListingError::Pending { message, .. } | ListingError::Fatal(message) => message,
            };
            assert_eq!(message, expected, "{name}");
        }
    });
}
