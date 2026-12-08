//! `unseen_paths`: the tracked paths with only the skip-worktree bit set, which git status does not look at.

use std::collections::HashSet;

use ccvcslib::{TrackedEntry, WorkTreeState};

use super::absence::Absence;
use super::absent_entry::AbsentEntry;

/// The paths of `tracked` with the skip-worktree bit set (state `LeftOut`) that `absent` does not list as `LeftOut`, in
/// `tracked`'s order: bit-only paths, which no sparse pattern leaves out, whether their file is on disk or deleted.
/// git status and `uncommitted_paths` do not look at a path while git reports it with the bit, so neither an edit
/// nor a deletion of it shows there, and its index id may be stale: its file is read as it stands. In a folder with
/// sparse checkout on, git clears the bit from a path whose file is present when it reads the index (unless
/// `sparse.expectFilesOutsideOfPatterns` is set), and git status then sees that path; this list holds only the paths
/// git still reports with the bit. In a jj workspace jj sets no skip-worktree bit, so this is empty in practice. A
/// path that is not UTF-8 is dropped, since no cover item can name it.
pub(crate) fn unseen_paths(tracked: &[TrackedEntry], absent: &[AbsentEntry]) -> Vec<String> {
    let left_out: HashSet<&str> =
        absent.iter().filter(|entry| entry.absence == Absence::LeftOut).map(|entry| entry.path.as_str()).collect();
    tracked
        .iter()
        .filter(|entry| matches!(entry.state, WorkTreeState::LeftOut))
        .filter_map(|entry| entry.path.to_str())
        .filter(|path| !left_out.contains(path))
        .map(str::to_owned)
        .collect()
}
