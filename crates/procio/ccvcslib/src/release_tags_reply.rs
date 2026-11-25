//! `release_tags_reply`: an `ls-remote --tags origin` reply read as its listing.

use super::git_reply::GitReply;
use super::{VcsError, VcsFailure};

/// A success is stdout as lossy UTF-8, trimmed. An exit is Failed with the message "<status or `signal`>: <first
/// stderr line>" (git's exit code, or the word `signal` when a signal ended git, then the first line git wrote to
/// stderr) and git's exit status carried; it is not read by `reply_error`, since a remote query outside a working
/// copy is still a failed remote query. Unavailable stays Unavailable.
pub(crate) fn release_tags_reply(reply: GitReply) -> Result<String, VcsError> {
    match reply {
        GitReply::Ok(bytes) => Ok(String::from_utf8_lossy(&bytes).trim().to_string()),
        GitReply::Exit { status, stderr } => Err(VcsError::Failed(VcsFailure {
            message: format!(
                "{}: {}",
                status.map_or_else(|| "signal".to_string(), |status| status.to_string()),
                stderr.lines().next().unwrap_or("")
            ),
            exit_status: status,
        })),
        GitReply::Unavailable => Err(VcsError::Unavailable),
    }
}
