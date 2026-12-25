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
    seen: Option<Instant>,
    reply: Mutex<Option<Traced>>,
}

impl Tracer for Sleeping {
    fn trace(&self, _: &OsStr, _: &[String], _: &Path, _: &[String], _: &[(String, String)], _: Duration,
        _: Option<&Path>) -> Traced {
        std::thread::sleep(self.wake.saturating_duration_since(Instant::now()));
        let mut reply = self.reply.lock().unwrap().take().expect("unexpected command");
        reply.seen = Some(self.seen.unwrap_or_else(Instant::now));
        reply
    }
}

#[test]
fn a_listing_is_judged_by_when_its_exit_is_seen() {
    fixture::fixture("pytest", &[], |ctx| {
        let bound = Instant::now() + Duration::from_secs(3);
        cjin_runner::bound_invocation(bound);
        std::thread::scope(|scope| {
            let cases = [
                ("failure seen before", 1, Instant::now(), None, "Listing sample failed (exit 1)"),
                ("complete answer seen after", 5, bound + Duration::from_millis(100), None,
                    "Listing sample was stopped at the bound --within gave this invocation. Give a larger --within, or none."),
                ("exit seen before, returned after", 1, bound + Duration::from_millis(100),
                    Some(bound - Duration::from_millis(100)), "Listing sample failed (exit 1)"),
            ];
            let handles: Vec<_> = cases.into_iter().map(|(name, code, wake, seen, expected)| scope.spawn(move || {
                let tracer = Sleeping {
                    wake, seen,
                    reply: Mutex::new(Some(Traced { code: Some(code), ..Default::default() })),
                };
                let error = Pytest::new(Execution { tracer: &tracer, ..ctx })
                    .list(&ctx.config.runners[0], "sample").err().expect(name);
                assert!(tracer.reply.lock().unwrap().is_none(), "{name}: listing never ran");
                let message = match error {
                    ListingError::Pending { message, .. } | ListingError::Fatal(message) => message,
                };
                assert_eq!(message, expected, "{name}");
            })).collect();
            for handle in handles { handle.join().unwrap(); }
        });
    });
}
