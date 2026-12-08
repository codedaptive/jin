//! `ProbePlan`: whether a runner's tool is asked its version for a run, and what is recorded when it is not.
//!
//! No sibling unit tests: it holds no logic. Each runner's `probe_plan` is proved by its own tests.

/// What `versions_with` does for one tool of a run, as the runner's `probe_plan` says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ProbePlan {
    /// Asked through the runner's `version_probe`.
    Ask,
    /// A covered file pins it, so it is not asked and not recorded.
    Pinned,
    /// Jin cannot ask the program that runs without risk, or cannot tell which it is: not asked, and recorded
    /// `(unreadable)`.
    Unreadable,
}
