//! `absence_of`: why one tracked path's file is not in the folder, if it is not.

use ccvcslib::WorkTreeState;

use super::absence::Absence;
use super::in_sparse_patterns::in_sparse_patterns;

/// The absence of tracked `path` (`/`-separated, from the repository top) whose work-tree `state` git reports, or
/// `None` when it is checked out. In a git folder (`jj_patterns` `None`) skip-worktree is left out and a missing file
/// is a deletion. In a jj workspace, where jj sets no skip-worktree bit, the patterns decide for a path git lists as
/// absent: a deletion when they check it out, and outside them `LeftOut`, which says only that the patterns leave the
/// path out. In a jj workspace `folder_absences` takes the deletions inside the patterns from here, and decides a path
/// outside them by jj's working-copy commit, which is what the folder holds: left out when it holds the path, deleted
/// when it does not.
pub(crate) fn absence_of(path: &str, state: WorkTreeState, jj_patterns: Option<&[String]>) -> Option<Absence> {
    match (state, jj_patterns) {
        (WorkTreeState::CheckedOut, _) => None,
        (WorkTreeState::LeftOut | WorkTreeState::Missing, Some(patterns)) if !in_sparse_patterns(path, patterns) => {
            Some(Absence::LeftOut)
        }
        (WorkTreeState::LeftOut | WorkTreeState::Missing, Some(_)) => Some(Absence::Deleted),
        (WorkTreeState::LeftOut, None) => Some(Absence::LeftOut),
        (WorkTreeState::Missing, None) => Some(Absence::Deleted),
    }
}
