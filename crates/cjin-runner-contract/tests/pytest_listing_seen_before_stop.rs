// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;

use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner, StopKind};
use cjin_runner_pytest::Pytest;
use cjin_tracer::{Traced, Tracer};
use std::{ffi::OsStr, path::Path, sync::Mutex, time::{Duration, Instant}};

struct Ends {
    seen_before_request: bool,
    reply: Mutex<Option<Traced>>,
}

impl Tracer for Ends {
    fn trace(&self, _: &OsStr, _: &[String], _: &Path, _: &[String], _: &[(String, String)], _: Duration,
        _: Option<&Path>) -> Traced {
        let mut reply = self.reply.lock().unwrap().take().expect("unexpected command");
        if self.seen_before_request {
            let seen = Instant::now();
            std::thread::sleep(Duration::from_millis(5));
            cjin_runner::request_stop();
            reply.seen = Some(seen);
        } else {
            cjin_runner::request_stop();
            std::thread::sleep(Duration::from_millis(5));
            reply.seen = Some(Instant::now());
            cjin_runner::note_run_end();
        }
        reply
    }
}

#[test]
fn a_listing_is_kept_only_when_its_end_was_seen_before_the_stop() {
    fixture::fixture("pytest", &[], |ctx| {
        let stopped = "Listing sample was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
        let cases = [
            ("exit seen before the stop, returned after", true, 1, None, "1:Listing sample failed (exit 1)", 0),
            ("failure seen after the stop", false, 1, Some(StopKind::Ended), stopped, 1),
            ("clean exit seen after the stop", false, 0, Some(StopKind::Ended), stopped, 1),
        ];
        let mut failures = Vec::new();
        for (name, seen_before_request, code, expected_stop, expected_message, expected_count) in cases {
            let tracer = Ends {
                seen_before_request,
                reply: Mutex::new(Some(Traced { code: Some(code), ..Default::default() })),
            };
            let before = cjin_runner::runs_ended();
            let error = Pytest::new(Execution { tracer: &tracer, ..ctx })
                .list(&ctx.config.runners[0], "sample").err().expect(name);
            assert_eq!(cjin_runner::runs_ended() - before, expected_count, "{name}");
            assert!(tracer.reply.lock().unwrap().is_none(), "{name}: listing never ran");
            match (expected_stop, error) {
                (None, ListingError::Fatal(message)) => assert_eq!(message, expected_message, "{name}"),
                (Some(kind), ListingError::Pending { message, stop, .. }) => {
                    assert_eq!(message, expected_message, "{name}");
                    assert_eq!(stop, Some(kind), "{name}: {message}");
                }
                (_, other) => failures.push(format!("{name}: {other:?}")),
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    });
}
