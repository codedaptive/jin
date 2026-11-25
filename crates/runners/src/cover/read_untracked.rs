//! `read_untracked`: one untracked path listed in a repository (by `untracked_entries`), read from disk.
//!
//! It reads real files and starts git for a nested repository, so it has no unit tests; tests/run_check proves it.

use std::io::ErrorKind;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use super::nested_repository::nested_repository;
use super::untracked_path::UntrackedPath;

/// The untracked path `listed` under `dir` as it stands now, with `symlink_metadata` as `read_entry` does: a link
/// by its target's raw bytes (a dangling link included; unlike `read_entry`, a target that is not UTF-8 is kept,
/// not refused), a path git lists with a trailing `/` or that stands as a directory (a nested repository) under
/// its path without the `/` by its commit and changes, a file by its executable bit and bytes. A path gone from
/// disk since git listed it is `None`; any other read error names the path.
pub(crate) fn read_untracked(dir: &Path, listed: &str) -> Result<Option<UntrackedPath>, String> {
    let path = listed.strip_suffix('/').unwrap_or(listed).to_owned();
    let full = dir.join(&path);
    let cannot = |err: &dyn std::fmt::Display| format!("could not read untracked {path}: {err}");
    let meta = match std::fs::symlink_metadata(&full) {
        Ok(meta) => meta,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(cannot(&err)),
    };
    let entry = if meta.file_type().is_symlink() {
        let target = std::fs::read_link(&full).map_err(|err| cannot(&err))?.as_os_str().as_bytes().to_vec();
        UntrackedPath::Link { path, target }
    } else if listed.ends_with('/') || meta.is_dir() {
        let content = nested_content(&full).map_err(|err| cannot(&err))?;
        UntrackedPath::Repository { path, content }
    } else {
        let bytes = std::fs::read(&full).map_err(|err| cannot(&err))?;
        UntrackedPath::File { path, executable: meta.permissions().mode() & 0o111 != 0, bytes }
    };
    Ok(Some(entry))
}

/// A nested repository's commit as `nested_repository` gives it, a NUL, and its changes not yet committed.
fn nested_content(dir: &Path) -> Result<Vec<u8>, String> {
    let (commit, changes) = nested_repository(dir)?;
    let mut content = commit.into_bytes();
    content.push(0);
    content.extend(changes);
    Ok(content)
}
