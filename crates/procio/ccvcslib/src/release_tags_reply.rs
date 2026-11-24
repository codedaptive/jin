//! `release_tags_reply`: an `ls-remote --tags origin` reply read as its listing.

use super::git_reply::GitReply;
use super::VcsError;

/// A success is stdout as lossy UTF-8, trimmed. An exit is Failed("<status or `signal`>: <first stderr line>"),
/// the words crates/builder/src/kit_release/check_kit_releases_with.rs:46 puts after "git exited"; it is not read
/// by `reply_error`, since a remote query outside a working copy is still a failed remote query. Unavailable stays
/// Unavailable.
pub(crate) fn release_tags_reply(reply: GitReply) -> Result<String, VcsError> {
    match reply {
        GitReply::Ok(bytes) => Ok(String::from_utf8_lossy(&bytes).trim().to_string()),
        GitReply::Exit { status, stderr } => Err(VcsError::Failed(format!(
            "{}: {}",
            status.map_or_else(|| "signal".to_string(), |status| status.to_string()),
            stderr.lines().next().unwrap_or("")
        ))),
        GitReply::Unavailable => Err(VcsError::Unavailable),
    }
}
