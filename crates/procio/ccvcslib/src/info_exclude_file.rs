//! `info_exclude_file`: where a working copy's own `info/exclude` file is.

use super::dot_git_entry::DotGitEntry;
use super::gitdir_target::gitdir_target;
use std::path::{Path, PathBuf};

/// `<git dir>/info/exclude` for `dir`, whether or not it exists: `dir/.git/info/exclude` for a `.git` folder; for a
/// pointer file, its target (`gitdir_target`, the fork's parse) joined to `dir` (an absolute target replaces `dir`; no
/// normalization), so a linked worktree gives its per-worktree folder, which git does not read but the fork does
/// (4fdda779 src/extraction/index.ts:499-512, :571; S-103); `None` when `dir` has no `.git` of its own or the pointer
/// names no target.
pub(crate) fn info_exclude_file(dir: &Path, entry: DotGitEntry) -> Option<PathBuf> {
    let git_dir = match entry {
        DotGitEntry::Folder => dir.join(".git"),
        DotGitEntry::Pointer(text) => dir.join(gitdir_target(&text)?),
        DotGitEntry::Absent => return None,
    };
    Some(git_dir.join("info").join("exclude"))
}
