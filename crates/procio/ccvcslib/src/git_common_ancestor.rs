//! `git_common_ancestor`: the nearest commit a user-given name shares with the checked-out one.

use super::git_run::git_run;
use super::is_option_like::is_option_like;
use super::optional_revision_reply::optional_revision_reply;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git merge-base <name> HEAD` in `dir`, read by `optional_revision_reply`: None when the two share no history (git
/// exits 1). A name that names nothing is Failed (git exits 128); the fork returns null for both, and its caller asks
/// `refExists` first, so callers here ask `resolve_revision` first. A name `is_option_like` is None without running
/// git. The fork's merge-base call (4fdda779 src/extensions/queries/blast/diff.ts:181), with `core.quotePath=false`
/// as the fork's runner sets it.
pub(crate) fn git_common_ancestor(policy: GitEnvPolicy, dir: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
    if is_option_like(name) {
        return Ok(None);
    }
    let args = ["-c", "core.quotePath=false", "merge-base", name, "HEAD"];
    optional_revision_reply(git_run(dir, &args, policy))
}
