//! `list_folder`: every path git sees in a folder.
//!
//! It starts git, so it has no unit tests; tests/run_check proves it.

use std::path::{Path, PathBuf};

use ccvcslib::{GitVcs, Vcs};

use super::listed_paths::listed_paths;

/// Every path git sees in the work tree of `repo_root`: tracked (a tracked file deleted from the folder is still
/// listed) and untracked but not ignored, each relative to the top of the repository (untracked ones are relative to
/// `repo_root`, so it must be the top), sorted, each once. A submodule is listed as its path, and an untracked
/// nested repository as its path with a trailing `/`.
pub(crate) fn list_folder(repo_root: &Path) -> Result<Vec<String>, String> {
    let vcs = GitVcs::default();
    let tracked: Vec<PathBuf> = vcs
        .tracked_entries(repo_root)
        .map_err(|err| err.to_string())?
        .into_iter()
        .map(|entry| entry.path)
        .collect();
    listed_paths(&tracked, &vcs.untracked_entries(repo_root).map_err(|err| err.to_string())?)
}
