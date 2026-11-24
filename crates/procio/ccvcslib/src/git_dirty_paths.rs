//! `git_dirty_paths`: the paths below a folder that git reports as changed in the working tree.

use super::git_run::git_run;
use super::parse_porcelain_status::parse_porcelain_status;
use super::reply_text::reply_text;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// The paths `git status` reports below `dir`, relative to `dir`, the answer the fork's `gitRepoPrefix` and
/// `collectGitStatus` give (4fdda779 src/extraction/index.ts:1510-1523, :1718-1734; the fork runs
/// `status --porcelain --no-renames -z -uall`): `rev-parse --show-prefix` (trimmed; empty at the root), then
/// Tessera's own form, `status --porcelain=v2 -z --untracked-files=all -- .`, read by `parse_porcelain_status`. Either
/// call failing is its `reply_error`.
pub(crate) fn git_dirty_paths(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<String>, VcsError> {
    let prefix = reply_text(git_run(dir, &["rev-parse", "--show-prefix"], policy))?;
    let args = ["status", "--porcelain=v2", "-z", "--untracked-files=all", "--", "."];
    let status = reply_text(git_run(dir, &args, policy))?;
    Ok(parse_porcelain_status(&status, prefix.trim()))
}
