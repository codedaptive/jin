//! seam_error_from_vcs: why a version-control question stopped a verb, as the seam says it, given whether git is
//! installed.
use super::SeamError;
use ccvcslib::VcsError;

/// Not a working copy is `NotGitRepo`. `Unavailable` is "not available" when git is not installed (`git_installed`
/// false); with git installed it could not be run or was stopped before it answered, which broke the run. A failure broke the run, in
/// git's words, and says nothing about the checks. Any other error ccvcslib reports (a later version's `Stopped`) also
/// broke the run: it could not finish, which is never a pass.
pub(crate) fn seam_error_from_vcs(e: &VcsError, git_installed: bool) -> SeamError {
    match e {
        VcsError::NotAWorkingCopy => SeamError::NotGitRepo,
        VcsError::Unavailable if !git_installed => SeamError::NotAvailable { tool: "git".into() },
        VcsError::Unavailable | VcsError::Failed(_) => SeamError::Broke(format!("git: {e}")),
        // Unreachable while ccvcslib v0.2.0 is pinned; v0.5.0 adds variants (`Stopped`).
        #[allow(unreachable_patterns)]
        _ => SeamError::Broke(format!("git: {e}")),
    }
}
