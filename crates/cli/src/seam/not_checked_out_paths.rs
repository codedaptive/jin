//! not_checked_out_paths: the paths of a git index listing that are not checked out, as the text ccjin names paths by.
use ccvcslib::{TrackedEntry, WorkTreeState};

/// Every path of `entries` (ccvcslib's `tracked_entries`) whose file is not checked out: skip-worktree (outside a git
/// sparse checkout's cone) or missing (outside a jj sparse folder's cone, where jj sets no skip-worktree bits, or
/// deleted from the disk). In their order, as UTF-8 text with `/` between parts. A path that is not UTF-8 is dropped,
/// since no cover item can name it.
pub(crate) fn not_checked_out_paths(entries: &[TrackedEntry]) -> Vec<String> {
    entries
        .iter()
        .filter(|entry| entry.state != WorkTreeState::CheckedOut)
        .filter_map(|entry| entry.path.to_str().map(str::to_owned))
        .collect()
}
