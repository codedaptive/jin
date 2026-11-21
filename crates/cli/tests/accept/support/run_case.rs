use std::any::Any;
use std::panic::{self, AssertUnwindSafe};

use super::{append_report, report_line, Checks, World};

/// Runs one acceptance case: a fresh World, `body` with it and the case's Checks, then one report line appended to the
/// report. A panic in the World or the body is the harness failing, kept as the failure "harness: <message>". Panics
/// with the line when the case did not pass, so cargo test, and make accept, fail until the item passes.
pub fn run_case(item: u32, body: impl FnOnce(&World, &mut Checks)) {
    let checks = case_checks(body);
    let line = report_line(item, &checks);
    append_report(&line);
    if !checks.passed() {
        panic!("{line}");
    }
}

/// The case's checks, from a fresh World and `body`, with a panic kept as a harness failure.
pub(super) fn case_checks(body: impl FnOnce(&World, &mut Checks)) -> Checks {
    let mut checks = Checks::new();
    let ran = panic::catch_unwind(AssertUnwindSafe(|| body(&World::new(), &mut checks)));
    if let Err(payload) = ran {
        checks.check(false, &format!("harness: {}", message(payload.as_ref())));
    }
    checks
}

fn message(payload: &(dyn Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "a panic with no message".to_string())
}
