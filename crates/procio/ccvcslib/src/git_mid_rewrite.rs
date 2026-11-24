//! `git_mid_rewrite`: whether git is rewriting a working copy right now.

use super::dot_git_entry::DotGitEntry;
use super::gitdir_target::gitdir_target;
use super::read_dot_git_entry::read_dot_git_entry;
use std::path::Path;

/// The locks git holds while a command rewrites the index or moves HEAD (checkout, merge, rebase steps, reset,
/// commit). Files appear and vanish in waves while either exists, so a burst emitted mid-operation would be a
/// half-applied tree.
const GIT_LOCKS: [&str; 2] = ["index.lock", "HEAD.lock"];

/// Whether `dir`'s per-worktree git folder holds one of `GIT_LOCKS` (S-110). That folder is `dir/.git` when it is a
/// folder (a main checkout), or the target a `.git` pointer file names (a linked worktree or submodule), joined to
/// `dir` (an absolute target replaces `dir`). The pointer is read with vcs's one gitdir parse (`gitdir_target`), so a
/// blank first `gitdir:` line reads the following line; a non-UTF-8 pointer is decoded lossily, as
/// `read_dot_git_entry` does, and answers from its target. No `.git`, an unreadable `.git`, a pointer naming no
/// target and a missing target folder are all false. Read from disk, not asked of git: it runs on every
/// emission.
pub(crate) fn git_mid_rewrite(dir: &Path) -> bool {
    let git_dir = match read_dot_git_entry(dir) {
        DotGitEntry::Folder => dir.join(".git"),
        DotGitEntry::Pointer(text) => match gitdir_target(&text) {
            Some(target) => dir.join(target),
            None => return false,
        },
        DotGitEntry::Absent => return false,
    };
    GIT_LOCKS.iter().any(|lock| git_dir.join(lock).exists())
}
