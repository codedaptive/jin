//! checked_out_paths: the files git tracks in a repository that are checked out.
//! No sibling unit test: it runs git. The ZITs integration::init_verb_tests and declared_checks_integration
//! (declared_checks_tests.rs) cover it.
use super::seam_error_from_git::seam_error_from_git;
use super::SeamError;
use ccvcslib::{GitVcs, Vcs, WorkTreeState};
use std::path::{Path, PathBuf};

/// The paths, from `top`, of ccvcslib's `tracked_entries` that are checked out, in git's order: a tracked file missing
/// from the disk and every skip-worktree entry are left out.
pub(crate) fn checked_out_paths(top: &Path) -> Result<Vec<PathBuf>, SeamError> {
    let entries = GitVcs::default().tracked_entries(top).map_err(|e| seam_error_from_git(&e))?;
    Ok(entries.into_iter().filter(|entry| entry.state == WorkTreeState::CheckedOut).map(|entry| entry.path).collect())
}
