//! seam_error_from_git: why a git question stopped a verb, as the seam says it.
//! No sibling unit test: it reads PATH. seam_error_from_vcs_tests covers the decision it hands on.
use super::seam_error_from_vcs::seam_error_from_vcs;
use super::SeamError;
use ccvcslib::VcsError;

/// `e` as `seam_error_from_vcs` says it. ccvcslib's `Unavailable` covers both git missing and git that could not be
/// run or was stopped before it answered; ccjin answers the first "not installed" (exit 3) and the second a broken run
/// (exit 5), so for that error alone git is looked up on PATH to tell them apart.
pub(crate) fn seam_error_from_git(e: &VcsError) -> SeamError {
    let git_installed = matches!(e, VcsError::Unavailable) && procio::which("git").is_some();
    seam_error_from_vcs(e, git_installed)
}
