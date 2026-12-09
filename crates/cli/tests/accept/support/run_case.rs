use std::any::Any;
use std::panic::{self, AssertUnwindSafe};

use super::{append_report, case_evidence, report_line, Checks, World};

/// Runs one acceptance case: a fresh World, `body` with it and the case's Checks, then one report line appended to the
/// report. A panic in the World or the body is the harness failing, kept as the failure "harness: <message>". Panics
/// when the case did not pass, so cargo test, and make accept, fail until the item passes; the panic message is the
/// line and then, when the case left any, the tail of the case's ccjin logs, since the World and the logs in it are
/// gone once the case ends.
pub fn run_case(item: u32, body: impl FnOnce(&World, &mut Checks)) {
    let (checks, evidence) = case_checks(body);
    let line = report_line(item, &checks);
    append_report(&line);
    if checks.passed() {
        return;
    }
    if evidence.is_empty() {
        panic!("{line}");
    }
    panic!("{line}\nthe case's ccjin logs:\n{evidence}");
}

/// The case's checks, from a fresh World and `body`, with a panic kept as a harness failure; and, when they did not
/// pass, the World's ccjin logs (see `case_evidence`), read before the World is dropped. "" when they passed or the
/// World could not be made.
pub(super) fn case_checks(body: impl FnOnce(&World, &mut Checks)) -> (Checks, String) {
    let mut checks = Checks::new();
    let world = match panic::catch_unwind(World::new) {
        Ok(world) => world,
        Err(payload) => {
            checks.check(false, &harness(payload.as_ref()));
            return (checks, String::new());
        }
    };
    if let Err(payload) = panic::catch_unwind(AssertUnwindSafe(|| body(&world, &mut checks))) {
        checks.check(false, &harness(payload.as_ref()));
    }
    let evidence = if checks.passed() { String::new() } else { case_evidence(&world.root) };
    (checks, evidence)
}

fn harness(payload: &(dyn Any + Send)) -> String {
    let message = payload
        .downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "a panic with no message".to_string());
    format!("harness: {message}")
}
