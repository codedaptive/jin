//! not_checked_out_paths: the paths in git's index that are not checked out, as the text tn names paths by.
use super::SeamError;
use std::path::Path;

/// Every path ccvcslib's `tracked_entries` lists for the repository at `top` whose file is not checked out:
/// skip-worktree (outside a git sparse checkout's cone) or missing (outside a jj sparse folder's cone, where jj sets no
/// skip-worktree bits, or deleted from the disk). In git's order, as UTF-8 text; a path that is not UTF-8 is dropped,
/// since no cover item can name it. Off unix ccvcslib's `tracked_entries` fails the whole listing on a path that is
/// not UTF-8, so this does not ask it there and answers empty, and a cover glob is checked against the checked-out
/// paths only.
#[cfg(unix)]
pub(crate) fn not_checked_out_paths(top: &Path) -> Result<Vec<String>, SeamError> {
    use ccvcslib::{GitVcs, Vcs, WorkTreeState};
    let entries = GitVcs::default()
        .tracked_entries(top)
        .map_err(|e| super::seam_error_from_git::seam_error_from_git(&e))?;
    Ok(entries
        .into_iter()
        .filter(|entry| entry.state != WorkTreeState::CheckedOut)
        .filter_map(|entry| entry.path.into_os_string().into_string().ok())
        .collect())
}

#[cfg(not(unix))]
pub(crate) fn not_checked_out_paths(_top: &Path) -> Result<Vec<String>, SeamError> {
    Ok(Vec::new())
}
