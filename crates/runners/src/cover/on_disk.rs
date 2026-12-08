//! `on_disk`: whether a repository path's file is on disk.
//!
//! It reads the disk, so it has no unit tests; tests/run_check/jj_deleted_outside.rs and sparse_clean.rs prove it.

use std::io::ErrorKind;
use std::path::Path;

/// Whether `path` is on disk under `repo_root`, a link counted as itself; an error other than not found is an error.
pub(crate) fn on_disk(repo_root: &Path, path: &str) -> Result<bool, String> {
    match std::fs::symlink_metadata(repo_root.join(path)) {
        Ok(_) => Ok(true),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(false),
        Err(err) => Err(format!("could not look at {path}: {err}")),
    }
}
