//! `VcsFailure`: what `VcsError::Failed` carries.

/// Why git gave no answer, in words, and git's exit code when the failure is git exiting non-zero with a code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VcsFailure {
    /// Why there is no answer: git's own words when git said why, else the crate's.
    pub message: String,
    /// Git's exit code when git exited non-zero with one; None when the failure is not an exit (an answer that
    /// cannot be used, a request the crate refuses) or a signal ended git.
    pub exit_status: Option<i32>,
}
