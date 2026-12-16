//! The two limits Jin keeps (ruling 52): one on a test's run and one on a build. Neither bounds an invocation; a
//! caller bounds that with `prove --within`.
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// The limit on one test's run: a file run of n tests has n times it, and a test that passes it alone ends as its
/// error, with feedback that it is slow.
pub const TEST_DEADLINE: Duration = Duration::from_secs(30);

/// A build that passes this ends as a failed build, whatever `--within` says.
pub const BUILD_DEADLINE: Duration = Duration::from_secs(6 * 60);

/// The moment past which no build of this invocation may run: the caller's bound and one test's limit (ruling 49).
static BUILDS_END: OnceLock<Instant> = OnceLock::new();

/// Builds of this invocation stop at `end` (set once, by `prove --within`).
pub fn bound_builds(end: Instant) {
    let _ = BUILDS_END.set(end);
}

/// The limit on a build starting now: `BUILD_DEADLINE`, or less when the invocation is bounded; and whether the bound
/// is what limits it.
pub fn build_limit() -> (Duration, bool) {
    match BUILDS_END.get() {
        Some(end) if end.saturating_duration_since(Instant::now()) < BUILD_DEADLINE => {
            (end.saturating_duration_since(Instant::now()).max(Duration::from_secs(1)), true)
        }
        _ => (BUILD_DEADLINE, false),
    }
}
