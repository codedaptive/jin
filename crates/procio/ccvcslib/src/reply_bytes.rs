//! `reply_bytes`: a git reply's stdout as raw bytes, or the error it means.

use super::git_reply::GitReply;
use super::reply_error::reply_error;
use super::VcsError;

/// stdout of a successful reply exactly as git wrote it; any other reply as `reply_error` reads it.
pub(crate) fn reply_bytes(reply: GitReply) -> Result<Vec<u8>, VcsError> {
    match reply {
        GitReply::Ok(bytes) => Ok(bytes),
        other => Err(reply_error(other)),
    }
}
