//! The two limits Jin keeps (ruling 52): one on a test's run and one on a build; and the one deadline a caller gives
//! an invocation with `prove --within`, which every untraced command, build and listing of it keeps (ruling 61).
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// The limit on one test's run: a file run of n tests has n times it, and a test that passes it alone ends as its
/// error, with feedback that it is slow.
pub const TEST_DEADLINE: Duration = Duration::from_secs(30);

/// Makes `run` its test's error when the test passed but its own time, `own_ms`, passed the limit on one test (ruling
/// 52), though the file run that held it finished within the limits of all its tests: the test is slow. A failure or
/// an error the tool reported stays as it was (ruling 73). A runner that cannot tell one test's time from its file
/// run's retries the run test by test instead.
pub fn past_limit(run: &mut crate::TestRun, own_ms: i64) {
    if run.outcome == "pass" && own_ms > TEST_DEADLINE.as_millis() as i64 {
        run.outcome = "error".into();
        run.why = format!(
            "it took {:.1} s, past the {} s limit on one test, though its file's run finished: the test is slow. Make it \
             faster, or split it.", own_ms as f64 / 1000.0, TEST_DEADLINE.as_secs()
        );
    }
}

/// A build that passes this ends as a failed build, whatever `--within` says.
pub const BUILD_DEADLINE: Duration = Duration::from_secs(6 * 60);

/// The one moment past which no build, listing or other command of this invocation runs: the caller's bound, with
/// nothing added (ruling 61). A test run still running at it is stopped (`test_limit`).
static INVOCATION_END: OnceLock<Instant> = OnceLock::new();

/// This invocation stops at `end` (set once, by `prove --within`).
pub fn bound_invocation(end: Instant) {
    let _ = INVOCATION_END.set(end);
}

/// The deadline of this invocation, if bounded.
pub fn deadline() -> Option<Instant> {
    INVOCATION_END.get().copied()
}

/// The limit on a build or other untraced command starting now: `BUILD_DEADLINE`, or the time left of the invocation's
/// bound when that is less, with nothing added (none once it has passed); and whether the bound is what limits it.
pub fn build_limit() -> (Duration, bool) {
    match INVOCATION_END.get() {
        Some(end) if end.saturating_duration_since(Instant::now()) < BUILD_DEADLINE => (end.saturating_duration_since(Instant::now()), true),
        _ => (BUILD_DEADLINE, false),
    }
}

/// The limit on a run of `cases` tests starting now: `TEST_DEADLINE` for each, or the time left of the invocation's
/// bound when that is less (ruling 88: the bound is overrun only by the time it takes to end what is running); and
/// whether the bound is what limits it, so that a run it stopped is left to run again, never taken for a slow test.
pub fn test_limit(cases: usize) -> (Duration, bool) {
    let own = TEST_DEADLINE * cases.max(1) as u32;
    match INVOCATION_END.get() {
        Some(end) if end.saturating_duration_since(Instant::now()) < own => (end.saturating_duration_since(Instant::now()), true),
        _ => (own, false),
    }
}

/// The message of a test run the invocation's bound stopped (ruling 88).
pub fn stopped_at_bound(id: &str, ran: Duration) -> String {
    format!("{id} was stopped by the bound --within gave this invocation after {:.1} s, before it ended; it runs again on the \
        next call. A test may take up to {} s: give a --within that leaves that much after building.", ran.as_secs_f64(), TEST_DEADLINE.as_secs())
}

/// How long the output of a command that ended is still read: a process it left running may hold its pipes open,
/// and the output a command wrote before it ended is read well within this. Never past the invocation's bound.
pub const PIPE_GRACE: Duration = Duration::from_secs(2);
