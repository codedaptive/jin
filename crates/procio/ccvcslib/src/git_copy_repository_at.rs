//! `git_copy_repository_at`: a new repository with its own copy of another's objects, detached at one revision.

use super::git_run_unlimited::git_run_unlimited;
use super::git_top_level::git_top_level;
use super::is_revision_id::is_revision_id;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// Refuses, before git runs, a revision that is not an object id (`is_revision_id`), an `into` (absolutized) that
/// exists (a dangling link included), leaving it as it was, an `into` with no parent folder and an `into` that is
/// not UTF-8. Then, with the top of `dir`'s working copy (`git_top_level`) as the source,
/// `git -c protocol.file.allow=always clone --quiet --no-checkout --no-hardlinks -- <top> <into>` in `into`'s
/// parent (objects copied: no hard links and no alternates, so nothing done in `into` reaches `dir`) and
/// `git -c core.autocrlf=false -c advice.detachedHead=false checkout --quiet --detach <revision>` in `into`: the
/// revision's tracked files, on no branch. A git failure is Failed with git's words; a copy whose checkout failed
/// is left where it was made, for the caller to remove. The clone and checkout run with no time limit
/// (`git_run_unlimited`): a copy takes as long as the repository needs; the `git_top_level` read stays bounded.
/// Answers what Tensile's runners ask git when they copy a nested repository at its pinned revision.
pub(crate) fn git_copy_repository_at(
    policy: GitEnvPolicy,
    dir: &Path,
    revision: &Revision,
    into: &Path,
) -> Result<(), VcsError> {
    if !is_revision_id(&revision.0) {
        return Err(VcsError::Failed("not a revision id".into()));
    }
    let into = std::path::absolute(into).map_err(|err| VcsError::Failed(format!("{}: {err}", into.display()).into()))?;
    if into.symlink_metadata().is_ok() {
        return Err(VcsError::Failed(format!("{} already exists", into.display()).into()));
    }
    let Some(parent) = into.parent() else {
        return Err(VcsError::Failed(format!("{} has no parent folder", into.display()).into()));
    };
    // git takes its arguments as text here; a lossy `into` would make a different folder than the one asked for.
    let Some(target) = into.to_str() else {
        return Err(VcsError::Failed(format!("{} is not valid UTF-8", into.display()).into()));
    };
    let top = git_top_level(policy, dir)?;
    let clone = [
        "-c",
        "protocol.file.allow=always",
        "clone",
        "--quiet",
        "--no-checkout",
        "--no-hardlinks",
        "--",
        &top.to_string_lossy(),
        target,
    ];
    reply_bytes(git_run_unlimited(parent, &clone, policy))?;
    let checkout =
        ["-c", "core.autocrlf=false", "-c", "advice.detachedHead=false", "checkout", "--quiet", "--detach", &revision.0];
    reply_bytes(git_run_unlimited(&into, &checkout, policy)).map(drop)
}
