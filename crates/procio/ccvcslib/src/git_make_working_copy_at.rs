//! `git_make_working_copy_at`: a new, detached working copy of a repository at one revision, sharing its objects.

use super::git_run_unlimited::git_run_unlimited;
use super::git_top_level::git_top_level;
use super::is_revision_id::is_revision_id;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// Refuses, before git runs, a revision that is not an object id (`is_revision_id`) and an `into` that exists
/// (a dangling link included), leaving it as it was, and an `into` that is not UTF-8. Then, with the top of `dir`'s
/// working copy (`git_top_level`) as the source, `git clone --quiet --shared --no-checkout -- <top> <into>` in
/// `into`'s parent (objects borrowed through alternates, none copied) and
/// `git -c advice.detachedHead=false checkout --quiet --detach <revision>` in `into`: the revision's tracked files
/// and nothing else, nested repositories not filled in. A git failure is Failed with git's words; a copy whose
/// checkout failed is left where it was made. The clone and checkout run with no time limit (`git_run_unlimited`):
/// a copy takes as long as the repository needs; the `git_top_level` read stays bounded. Answers what Tensile's runners
/// ask git when they make a scratch checkout of a revision.
pub(crate) fn git_make_working_copy_at(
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
    let clone = ["clone", "--quiet", "--shared", "--no-checkout", "--", &top.to_string_lossy(), target];
    reply_bytes(git_run_unlimited(parent, &clone, policy))?;
    let checkout = ["-c", "advice.detachedHead=false", "checkout", "--quiet", "--detach", &revision.0];
    reply_bytes(git_run_unlimited(&into, &checkout, policy)).map(drop)
}
