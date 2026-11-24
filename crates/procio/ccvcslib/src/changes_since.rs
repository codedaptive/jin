//! `ChangesSince`: where `Vcs::changes` starts counting.

use super::Revision;

/// The starting point of `Vcs::changes`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangesSince {
    /// From this revision (an object id) to the working tree, staged and unstaged edits alike.
    Revision(Revision),
    /// From the checked-out revision's parent to that revision: the last revision's own changes.
    LastRevision,
}
