//! `GitLimit`: whether one git call of the crate is time-limited.

/// How long a git call may run. Crate-private: the question decides it, never a caller of the crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GitLimit {
    /// A read: stopped when stuck or past its cap (`git_limit_bounds`), since a tool call waits on it.
    Bounded,
    /// A copy or write of a working copy (clone, checkout, init, add, update-index): it takes as long as the
    /// repository needs, and stopping it halfway would leave a partial copy or index behind.
    Unlimited,
}
