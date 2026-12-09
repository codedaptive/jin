//! `absence_of`: why one tracked path's file is not in the folder, if it is not.

use ccvcslib::WorkTreeState;

use super::absence::Absence;
use super::in_sparse_patterns::in_sparse_patterns;

/// The absence of tracked `path` (`/`-separated, from the repository top) whose work-tree `state` git reports, or
/// `None` when the folder holds it as it stands on disk.
///
/// In a git folder (`jj_patterns` `None`) `leaves_out` says whether the folder's sparse patterns leave the path out:
/// then it is `LeftOut` whatever its state, present on disk or not, and keys by its index entry. Inside the patterns a
/// checked-out path is read as it stands; one with only the skip-worktree bit (state `LeftOut`) is read as it stands
/// when `on_disk`, and is a deletion when not; a missing file is a deletion.
///
/// In a jj workspace, where jj sets no skip-worktree bit, `leaves_out` and `on_disk` are not read: the patterns decide.
/// A path outside them is `LeftOut` whatever its state, checked out on disk included, which says only that the patterns
/// leave the path out. Inside them a checked-out path is read as it stands and a path git lists as absent is a
/// deletion. In a jj workspace `folder_absences` takes the deletions inside the patterns from here, and decides a path
/// outside them by jj's working-copy commit, which is what the folder holds: left out when it holds the path, deleted
/// when it does not, whether or not its file is on disk.
pub(crate) fn absence_of(
    path: &str,
    state: WorkTreeState,
    jj_patterns: Option<&[String]>,
    leaves_out: bool,
    on_disk: bool,
) -> Option<Absence> {
    match (state, jj_patterns) {
        (_, Some(patterns)) if !in_sparse_patterns(path, patterns) => Some(Absence::LeftOut),
        (WorkTreeState::CheckedOut, Some(_)) => None,
        (WorkTreeState::LeftOut | WorkTreeState::Missing, Some(_)) => Some(Absence::Deleted),
        (_, None) if leaves_out => Some(Absence::LeftOut),
        (WorkTreeState::CheckedOut, None) => None,
        (WorkTreeState::LeftOut, None) if on_disk => None,
        (WorkTreeState::LeftOut | WorkTreeState::Missing, None) => Some(Absence::Deleted),
    }
}
