//! `reply_utf8_line`: a git reply that must hold a one-line answer in UTF-8.

use super::git_reply::GitReply;
use super::reply_error::reply_error;
use super::VcsError;

/// stdout of a successful reply with one trailing line feed stripped and nothing else, read strictly: a space, CR
/// or LF before that last LF is part of the path git printed, so trimming more would name another folder.
/// Bytes that are not UTF-8 are Failed("answer is not UTF-8"), because a path git prints in such bytes cannot be
/// given back faithfully as text, and a lossy one names no real folder. An answer empty after the strip is
/// `reply_error`'s Failed("empty answer"); any other reply the error `reply_error` reads from it.
pub(crate) fn reply_utf8_line(reply: GitReply) -> Result<String, VcsError> {
    let GitReply::Ok(bytes) = reply else {
        return Err(reply_error(reply));
    };
    let mut line = String::from_utf8(bytes).map_err(|_| VcsError::Failed("answer is not UTF-8".to_string()))?;
    if line.ends_with('\n') {
        line.pop();
    }
    if line.is_empty() {
        return Err(reply_error(GitReply::Ok(Vec::new())));
    }
    Ok(line)
}
