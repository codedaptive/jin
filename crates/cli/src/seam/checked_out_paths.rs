//! checked_out_paths: the files of a git index listing that are checked out.
use ccvcslib::{TrackedEntry, WorkTreeState};
use std::path::PathBuf;

/// The paths of `entries` (ccvcslib's `tracked_entries`) that are checked out, in their order: a tracked file missing
/// from the disk and every skip-worktree entry are left out.
pub(crate) fn checked_out_paths(entries: &[TrackedEntry]) -> Vec<PathBuf> {
    entries.iter().filter(|entry| entry.state == WorkTreeState::CheckedOut).map(|entry| entry.path.clone()).collect()
}
