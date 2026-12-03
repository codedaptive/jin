//! `folder_clean`: whether the folder holds no edit of its own against its commit.
//!
//! It starts git and jj, so it has no unit tests; tests/run_check/sparse_clean.rs proves it. Its decision,
//! `own_edits`, has its own.

use std::path::Path;

use ccvcslib::{GitVcs, Vcs};

use super::absent_paths::absent_paths;
use super::own_edits::own_edits;

/// Whether the folder at `repo_root` (the repository's top) is clean (spec s7): it holds no edit of its own against
/// the checked-out commit (in a jj folder git's HEAD, `@`'s parent, so an edit in `@` counts). A path that differs
/// from that commit, an untracked one included, is an edit, unless the folder's sparse patterns leave it out (spec
/// s8): so a sparse folder with nothing changed inside its patterns is clean. A deleted path is an edit.
pub fn folder_clean(repo_root: &Path) -> Result<bool, String> {
    let dirty = GitVcs::default().dirty_paths(repo_root).map_err(|err| err.to_string())?;
    Ok(own_edits(&dirty, &absent_paths(repo_root)?).is_empty())
}
