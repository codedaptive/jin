//! `git_revision_distance`: how many commits lie on either side of two commits.

use super::git_run::git_run;
use super::is_revision_id::is_revision_id;
use super::parse_revision_count::parse_revision_count;
use super::reply_text::reply_text;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git rev-list --count <a>...<b>` in `dir`, read by `parse_revision_count`. Both revisions must be object ids
/// (`is_revision_id`), checked before git runs, so neither can reach git as an option or a revision expression.
/// Same command as the fork's `commitDistance` (4fdda779
/// src/extensions/host/worktree-lifecycle/git.ts:261); asked at
/// crates/repo-state/src/worktree/git_commit_distance_distance.rs:12, whose walk-up at :11 stays with the caller.
pub(crate) fn git_revision_distance(
    policy: GitEnvPolicy,
    dir: &Path,
    a: &Revision,
    b: &Revision,
) -> Result<u64, VcsError> {
    if !is_revision_id(&a.0) || !is_revision_id(&b.0) {
        return Err(VcsError::Failed("not a revision id".to_string()));
    }
    let range = format!("{}...{}", a.0, b.0);
    parse_revision_count(&reply_text(git_run(dir, &["rev-list", "--count", &range], policy))?)
}
