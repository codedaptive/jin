//! `reply_error`: a git reply read as the `VcsError` it means.

use super::git_reply::GitReply;
use super::{VcsError, VcsFailure};

/// Exit 128 whose stderr says "not a git repository" (any case; `git_run` sets `LC_ALL=C`, so it is English) is
/// NotAWorkingCopy, as repo-state's common-dir answer reads it; any other exit is Failed with stderr trimmed and
/// git's exit status carried; Unavailable stays Unavailable. A success is Failed("empty answer") with no status:
/// callers pass one here when its output held no answer.
pub(crate) fn reply_error(reply: GitReply) -> VcsError {
    match reply {
        GitReply::Exit { status: Some(128), stderr } if stderr.to_lowercase().contains("not a git repository") => {
            VcsError::NotAWorkingCopy
        }
        GitReply::Exit { status, stderr } => {
            VcsError::Failed(VcsFailure { message: stderr.trim().to_string(), exit_status: status })
        }
        GitReply::Unavailable => VcsError::Unavailable,
        GitReply::Ok(_) => VcsError::Failed("empty answer".into()),
    }
}
