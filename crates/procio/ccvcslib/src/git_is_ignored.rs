//! `git_is_ignored`: whether git ignores one path.

use super::git_reply::GitReply;
use super::git_run::git_run;
use super::reply_error::reply_error;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git check-ignore -q <path made absolute>` run in `dir`, as the fork's
/// `isIgnoredByEnclosingRepo` (4fdda779 src/extraction/index.ts:1484-1495) asks it: exit 0 is ignored, exit 1
/// is not ignored, anything else its `reply_error`. A relative `path` is taken relative to `dir` (git runs there,
/// not in this process's directory); `dir.join(path)` is passed as it is when it cannot be made absolute.
pub(crate) fn git_is_ignored(policy: GitEnvPolicy, dir: &Path, path: &Path) -> Result<bool, VcsError> {
    let joined = dir.join(path);
    let absolute = std::path::absolute(&joined).unwrap_or(joined);
    match git_run(dir, &["check-ignore", "-q", &absolute.to_string_lossy()], policy) {
        GitReply::Ok(_) => Ok(true),
        GitReply::Exit { status: Some(1), .. } => Ok(false),
        other => Err(reply_error(other)),
    }
}
