//! seam_error_from_git: why a git operation stopped a verb, as the seam says it.
use super::SeamError;
use procio::{GitError, ProcError};

/// Not a repository is `NotGitRepo`; git not installed is "not available"; anything else broke the run and says
/// nothing about the checks.
pub(crate) fn seam_error_from_git(e: &GitError) -> SeamError {
    match e {
        GitError::NotARepository { .. } => SeamError::NotGitRepo,
        GitError::Run(ProcError::NotFound { .. }) => SeamError::NotAvailable { tool: "git".into() },
        _ => SeamError::Broke(e.to_string()),
    }
}
