//! `read_entry`: one listed path of a folder, read from disk.
//!
//! It reads real files and starts git for a submodule, so it has no unit tests; tests/run_check proves it.

use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use receipts::{CoverEntry, EntryContent};

use super::submodule_content::submodule_content;

/// The entry at `path` under `repo_root`, as it stands on disk now: a link by its target, a directory (a
/// submodule's checkout) by its commit and uncommitted changes, a file by its executable bit and bytes. A path
/// that is not on disk is `None`: a tracked file deleted from the folder is not code.
pub(crate) fn read_entry(repo_root: &Path, path: &str) -> Result<Option<CoverEntry>, String> {
    let full = repo_root.join(path);
    let cannot = |err: &dyn std::fmt::Display| format!("could not read {path}: {err}");
    let meta = match std::fs::symlink_metadata(&full) {
        Ok(meta) => meta,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(cannot(&err)),
    };
    let content = if meta.file_type().is_symlink() {
        let target = std::fs::read_link(&full).map_err(|err| cannot(&err))?;
        let target = target.to_str().ok_or_else(|| cannot(&"its link target is not UTF-8"))?.to_owned();
        EntryContent::Link { target }
    } else if meta.is_dir() {
        let (commit, uncommitted) = submodule_content(&full).map_err(|err| cannot(&err))?;
        EntryContent::Submodule { commit, uncommitted }
    } else {
        let bytes = std::fs::read(&full).map_err(|err| cannot(&err))?;
        EntryContent::File { executable: meta.permissions().mode() & 0o111 != 0, bytes }
    };
    Ok(Some(CoverEntry { path: path.to_owned(), content }))
}
