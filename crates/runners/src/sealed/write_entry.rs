//! `write_entry`: one covered entry written into a sealed copy.
//!
//! No sibling unit tests: it writes real files and starts git for submodules, so the zone integration tests in
//! `tests/run_check` (sealed_versions.rs, sealed_submodule.rs) prove it on unix.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use ccvcslib::RevisionEntryKind;
use receipts::{CoverEntry, EntryContent};

use super::write_submodule::write_submodule;

/// Writes one entry at its path under `root`, making its parent folders, and returns the kind the copy's index
/// records it with, or None when it is not added. A file whose bytes are held (no id, or bytes not empty) is written
/// from them; a file that holds only its id is taken from `stored` (the blobs `stored_files` read, removed here as
/// written) when its path is there, else copied from the same path under `repo_root`. Copying from the work tree is
/// safe: a file changed since it was read makes the copy's after-run hash differ from the before hash, and
/// `stood_still` makes that run broken. A file then gets `set_executable`; a link is written with `write_link`. A
/// submodule entry is written by `write_submodule` from the same path under `repo_root`, and is added, as a nested
/// repository, only when it is `declared` and now a checkout: adding a nested repository would make it a gitlink, and
/// git cannot add an absent path or a repository with no commit.
pub(crate) fn write_entry(
    root: &Path,
    repo_root: &Path,
    entry: &CoverEntry,
    declared: bool,
    stored: &mut BTreeMap<String, Vec<u8>>,
) -> Result<Option<RevisionEntryKind>, String> {
    let path = root.join(&entry.path);
    let failed = |err: io::Error| format!("could not write {} into the sealed copy: {err}", entry.path);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(failed)?;
    }
    match &entry.content {
        EntryContent::File { executable, bytes, id } => {
            if id.is_none() || !bytes.is_empty() {
                fs::write(&path, bytes).map_err(failed)?;
            } else if let Some(blob) = stored.remove(&entry.path) {
                fs::write(&path, blob).map_err(failed)?;
            } else {
                fs::copy(repo_root.join(&entry.path), &path).map_err(failed)?;
            }
            set_executable(&path, *executable).map_err(failed)?;
            Ok(Some(if *executable { RevisionEntryKind::ExecutableFile } else { RevisionEntryKind::File }))
        }
        EntryContent::Link { target } => {
            write_link(target, &path).map_err(failed)?;
            Ok(Some(RevisionEntryKind::Link))
        }
        EntryContent::Submodule { commit, .. } => {
            let checked_out = write_submodule(&repo_root.join(&entry.path), &path, commit, declared)?;
            Ok((checked_out && declared).then_some(RevisionEntryKind::NestedRepository))
        }
    }
}

/// Gives the written file at `path` mode 0o755 when `executable`, else 0o644.
#[cfg(unix)]
fn set_executable(path: &Path, executable: bool) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(if executable { 0o755 } else { 0o644 }))
}

/// Nothing to do: the file system has no exec bit, and the kind the copy's index records carries it.
#[cfg(not(unix))]
fn set_executable(_path: &Path, _executable: bool) -> io::Result<()> {
    Ok(())
}

/// Writes a symlink at `path` pointing at `target`.
#[cfg(unix)]
fn write_link(target: &str, path: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(target, path)
}

/// Writes a plain file at `path` holding `target`'s bytes, as Git for Windows checks out a link with `core.symlinks`
/// off; needs no symlink privilege, and the copy's index records it as a link.
#[cfg(not(unix))]
fn write_link(target: &str, path: &Path) -> io::Result<()> {
    fs::write(path, target)
}
