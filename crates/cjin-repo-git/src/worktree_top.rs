use ccvcslib::{GitVcs, Vcs};
use std::path::{Path, PathBuf};

pub fn worktree_top(dir: &Path) -> Result<PathBuf, String> {
    GitVcs::default().working_copy_root(dir).map_err(|e| format!("{} is not in a git worktree ({e}).", dir.display()))
}
