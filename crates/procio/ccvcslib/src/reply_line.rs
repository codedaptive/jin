//! `reply_line`: a git reply that must hold a one-line answer.

use super::git_reply::GitReply;
use super::reply_error::reply_error;
use super::reply_text::reply_text;
use super::VcsError;

/// stdout of a successful reply, trimmed; an empty answer is `reply_error`'s Failed("empty answer"), and any other
/// reply the error `reply_error` reads from it.
pub(crate) fn reply_line(reply: GitReply) -> Result<String, VcsError> {
    let line = reply_text(reply)?.trim().to_string();
    if line.is_empty() {
        return Err(reply_error(GitReply::Ok(Vec::new())));
    }
    Ok(line)
}
