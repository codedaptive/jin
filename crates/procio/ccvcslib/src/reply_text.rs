//! `reply_text`: a git reply's stdout as text, or the error it means.

use super::git_reply::GitReply;
use super::reply_error::reply_error;
use super::VcsError;

/// stdout of a successful reply as lossy UTF-8, untrimmed; any other reply as `reply_error` reads it.
pub(crate) fn reply_text(reply: GitReply) -> Result<String, VcsError> {
    match reply {
        GitReply::Ok(bytes) => Ok(String::from_utf8_lossy(&bytes).into_owned()),
        other => Err(reply_error(other)),
    }
}
