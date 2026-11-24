//! `optional_revision_reply`: a git reply that names one revision or, by exiting 1, none.

use super::git_reply::GitReply;
use super::reply_line::reply_line;
use super::{Revision, VcsError};

/// stdout of a successful reply, trimmed, as the revision; a blank answer is `reply_error`'s Failed("empty answer").
/// Exit 1 is None: `rev-parse --verify --quiet` exits 1 for a name that names no commit, and `merge-base` exits 1
/// when there is no common ancestor. Any other reply is the error `reply_error` reads from it.
pub(crate) fn optional_revision_reply(reply: GitReply) -> Result<Option<Revision>, VcsError> {
    match reply {
        GitReply::Exit { status: Some(1), .. } => Ok(None),
        other => reply_line(other).map(|line| Some(Revision(line))),
    }
}
