//! `VcsError`: why a version-control question got no answer.

use super::VcsFailure;

/// Why a `Vcs` method, or one of `GitVcs`'s own methods, gave no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VcsError {
    /// The folder is not inside a working copy.
    NotAWorkingCopy,
    /// The version-control system could not be run, or was stopped before it answered.
    Unavailable,
    /// It ran and failed, or gave an answer that cannot be used: the failure carries the message that says why
    /// and, when git exited non-zero with a code, that code.
    Failed(VcsFailure),
}
