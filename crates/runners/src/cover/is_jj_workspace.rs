//! `is_jj_workspace`: whether a folder outside the repository is a jj workspace git cannot see.
//!
//! It reads the disk, so it has no unit tests; tests/run_check/outside_state.rs proves it.

use std::path::Path;

/// Whether `dir` is a non-colocated jj workspace: `dir/.jj` is a folder (links followed) and `dir/.git` has no entry
/// at all (a link counts as an entry). A colocated workspace, with a `.git` beside its `.jj`, is a git checkout
/// instead.
pub(crate) fn is_jj_workspace(dir: &Path) -> bool {
    std::fs::metadata(dir.join(".jj")).is_ok_and(|meta| meta.is_dir())
        && std::fs::symlink_metadata(dir.join(".git")).is_err()
}
