//! `git_sibling_working_copies`: every worktree of a folder's repository.

use super::git_run::git_run;
use super::parse_worktree_list::parse_worktree_list;
use super::reply_text::reply_text;
use super::{GitEnvPolicy, SiblingWorkingCopy, VcsError};
use std::path::Path;

/// `git worktree list --porcelain` in `dir`, read by `parse_worktree_list`: the main checkout and each linked
/// worktree in git's order, roots as printed. Asked today at
/// crates/repo-state/src/worktree/list_git_worktrees.rs:16.
pub(crate) fn git_sibling_working_copies(
    policy: GitEnvPolicy,
    dir: &Path,
) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
    reply_text(git_run(dir, &["worktree", "list", "--porcelain"], policy)).map(|output| parse_worktree_list(&output))
}
