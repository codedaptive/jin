//! `git_top_level`: the top folder of the working copy a folder is in, as the checkpoint dirty hash names it.

use super::git_reply::GitReply;
use super::git_run::git_run;
use super::reply_bytes::reply_bytes;
use super::reply_error::reply_error;
use super::top_level_line::top_level_line;
use super::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

/// `git rev-parse --show-toplevel` in `dir`, read by `top_level_line` (one LF dropped, and on Windows one CR before it,
/// so a top level ending in a space keeps it; lossy UTF-8). An empty line is Failed("empty answer") as `reply_utf8_line` reads one: git never
/// prints an empty top level in a working copy. The fork's `gitTopLevel` (4fdda779
/// src/extensions/host/fresh/checkpoint.ts:160-175), unlike `git_working_copy_root`, which reads strictly (`reply_utf8_line`: Failed
/// on bytes that are not UTF-8) and drops no CR.
pub(crate) fn git_top_level(policy: GitEnvPolicy, dir: &Path) -> Result<PathBuf, VcsError> {
    let line = top_level_line(&reply_bytes(git_run(dir, &["rev-parse", "--show-toplevel"], policy))?);
    if line.is_empty() {
        return Err(reply_error(GitReply::Ok(Vec::new())));
    }
    Ok(PathBuf::from(line))
}
