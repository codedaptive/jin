use crate::vcs_read::vcs_read;
use ccvcslib::Vcs;
use std::path::{Path, PathBuf};

pub fn worktree_top(dir: &Path) -> Result<PathBuf, String> {
    vcs_read(
        "git rev-parse --show-toplevel",
        |vcs| vcs.working_copy_root(dir),
        |e| format!("{} is not in a git worktree ({e}).", dir.display()),
    )
}
