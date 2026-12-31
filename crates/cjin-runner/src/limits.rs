use crate::{in_force::in_force, slow_test, test_deadline};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

pub fn past_limit(run: &mut crate::TestRun, own_ms: i64) {
    if run.outcome == "pass" && u128::try_from(own_ms).is_ok_and(|ms| ms > test_deadline().as_millis()) {
        run.outcome = "error".into();
        run.reason = Some(cjin_rows::Reason::Limit);
        run.why = slow_test(Some(own_ms));
    }
}

static INVOCATION_END: OnceLock<Instant> = OnceLock::new();

pub use procio::{note_run_end, request_stop, runs_ended, stop_due, stop_requested, STOP_GRACE};

pub fn bound_invocation(end: Instant) {
    let _ = INVOCATION_END.set(end);
}

pub fn deadline() -> Option<Instant> {
    INVOCATION_END.get().copied()
}

pub fn build_limit(end: Option<Instant>) -> (Duration, bool) {
    let build = in_force().1;
    let now = Instant::now();
    let limit = end.map_or(build, |end| build.min(end.saturating_duration_since(now)));
    match deadline().map(|end| end.saturating_duration_since(now)) {
        Some(remaining) if remaining < limit => (remaining, true),
        _ => (limit, false),
    }
}

pub fn test_limit(cases: usize) -> (Duration, bool) {
    let own = test_deadline() * cases.max(1) as u32;
    match INVOCATION_END.get() {
        Some(end) if end.saturating_duration_since(Instant::now()) < own => (end.saturating_duration_since(Instant::now()), true),
        _ => (own, false),
    }
}

pub fn stopped_at_bound(id: &str, ran: Duration) -> String {
    format!("{id} was stopped by the bound --within gave this invocation after {:.1} s, before it ended; it runs again on the \
        next call. A test may take up to {} s: give a --within that leaves that much after building.", ran.as_secs_f64(), test_deadline().as_secs())
}
