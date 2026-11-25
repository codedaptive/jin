//! `git_working_copy_root`: the top folder of the working copy a folder is in.

use super::git_run::git_run;
use super::reply_utf8_line::reply_utf8_line;
use super::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

/// `git rev-parse --show-toplevel` in `dir`, as git prints it with one trailing line feed stripped and nothing else; an
/// empty answer, or one that is not UTF-8, is Failed. The command of the fork's `gitWorktreeRootAsync` (4fdda779
/// src/extensions/host/worktree-lifecycle/git.ts:196) and `getGitVisibleFiles` (src/extraction/index.ts:1536); asked at
/// crates/repo-state/src/worktree/git_worktree_root.rs:12, crates/shared/src/git/git_worktree_root.rs:12,
/// crates/source-files/src/discover/git/git_visible_files.rs:20 and crates/index/src/hooks/block_owner_owns.rs:14.
pub(crate) fn git_working_copy_root(policy: GitEnvPolicy, dir: &Path) -> Result<PathBuf, VcsError> {
    reply_utf8_line(git_run(dir, &["rev-parse", "--show-toplevel"], policy)).map(PathBuf::from)
}
