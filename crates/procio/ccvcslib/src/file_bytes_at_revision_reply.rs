//! `file_bytes_at_revision_reply`: a `git show <revision>:./<path>` reply read as the file's bytes.

use super::git_reply::GitReply;
use super::reply_error::reply_error;
use super::VcsError;

/// Exit 0 is the file's bytes exactly as git wrote them. Exit 128 with any of git's three "no file at that path"
/// messages is None: the path "does not exist in" the revision; it "exists on disk, but not in" it; or it "exists,
/// but not" there because the revision has it under the asking folder's prefix twice (`sub/sub/a.txt` for `a.txt`
/// asked from `sub`). Anything else is read by `reply_error`.
pub(crate) fn file_bytes_at_revision_reply(reply: GitReply) -> Result<Option<Vec<u8>>, VcsError> {
    match reply {
        GitReply::Ok(bytes) => Ok(Some(bytes)),
        GitReply::Exit { status: Some(128), stderr }
            if stderr.contains("does not exist in '")
                || stderr.contains("exists on disk, but not in '")
                || stderr.contains("exists, but not '") =>
        {
            Ok(None)
        }
        other => Err(reply_error(other)),
    }
}
