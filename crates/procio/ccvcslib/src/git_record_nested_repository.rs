//! `git_record_nested_repository`: a nested repository pinned in the index at one revision, without its folder.

use super::git_run_unlimited::git_run_unlimited;
use super::is_revision_id::is_revision_id;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// Refuses, before git runs, a revision that is not an object id (`is_revision_id`) and an empty `path`. Then
/// `git -c core.autocrlf=false update-index --add --cacheinfo 160000,<revision>,<path>` in `dir`: a gitlink at
/// `path` (relative to `dir`) in the index, whether or not a folder is there. `path` travels inside the one
/// `--cacheinfo` argument, so it never reaches git as an option. A git failure is Failed with git's words.
/// It writes the index, so it runs with no time limit (`git_run_unlimited`). Answers what Tensile's runners ask git
/// when they pin a nested repository in a sealed copy's index.
pub(crate) fn git_record_nested_repository(
    policy: GitEnvPolicy,
    dir: &Path,
    path: &str,
    revision: &Revision,
) -> Result<(), VcsError> {
    if !is_revision_id(&revision.0) {
        return Err(VcsError::Failed("not a revision id".to_string()));
    }
    if path.is_empty() {
        return Err(VcsError::Failed("empty nested repository path".to_string()));
    }
    let cacheinfo = format!("160000,{},{path}", revision.0);
    let args = ["-c", "core.autocrlf=false", "update-index", "--add", "--cacheinfo", &cacheinfo];
    reply_bytes(git_run_unlimited(dir, &args, policy)).map(drop)
}
