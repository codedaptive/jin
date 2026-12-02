//! not_checked_out_paths: the paths in git's index that are not checked out, as the text ccjin names paths by.
use super::seam_error_from_git::seam_error_from_git;
use super::SeamError;
use ccvcslib::{GitVcs, Vcs, WorkTreeState};
use std::path::Path;

/// Every path ccvcslib's `tracked_entries` lists for the repository at `top` whose file is not checked out:
/// skip-worktree (outside a git sparse checkout's cone) or missing (outside a jj sparse folder's cone, where jj sets no
/// skip-worktree bits, or deleted from the disk). In git's order, as UTF-8 text with `/` between parts. On unix a path
/// that is not UTF-8 is dropped, since no cover item can name it; off unix ccvcslib fails the whole listing on such a
/// path, and that error is returned.
pub(crate) fn not_checked_out_paths(top: &Path) -> Result<Vec<String>, SeamError> {
    let entries = GitVcs::default().tracked_entries(top).map_err(|e| seam_error_from_git(&e))?;
    Ok(entries
        .into_iter()
        .filter(|entry| entry.state != WorkTreeState::CheckedOut)
        .filter_map(|entry| entry.path.into_os_string().into_string().ok())
        .collect())
}
