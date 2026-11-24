//! `git_limit_bounds`: the stall and cap a `GitLimit` gives `wait_bounded`, or none.

use super::git_limit::GitLimit;
use std::time::Duration;

/// How long a git call may stay stuck (waiting on something, not ready to run, using no CPU) before it is
/// taken as hung and killed. A tool call waits on these, and a hung git must not hold it indefinitely (the
/// fork bounds the git calls these reproduce at 5 to 60 s of wall time, by call; 10 s of no progress is a hung git,
/// and leaves room for a kernel wait under extreme load).
const GIT_STALL: Duration = Duration::from_secs(10);

/// Bound on a git call that keeps working: generous, since a starved machine (a test run reniced under a
/// full load) can stretch a 30 ms `rev-parse` to seconds, yet a git spinning in a loop still ends.
const GIT_CAP: Duration = Duration::from_secs(60);

/// `(stall, cap)` for a Bounded call (`GIT_STALL`, `GIT_CAP`); None for an Unlimited one, which is waited for
/// until it exits.
pub(crate) fn git_limit_bounds(limit: GitLimit) -> Option<(Duration, Duration)> {
    match limit {
        GitLimit::Bounded => Some((GIT_STALL, GIT_CAP)),
        GitLimit::Unlimited => None,
    }
}
