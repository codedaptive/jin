//! `write_sealed_copy`: every entry git sees, as read for the before hash, written out into a new scratch folder
//! for a sealed run (spec s8).
//!
//! No sibling unit tests: it writes real files and runs git, so the zone integration tests (ZITs) in
//! `tests/run_check` prove it on unix. Its pure part, `sealed_refusal`, has its own.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

use ccvcslib::{GitVcs, Revision, RevisionEntryKind, Vcs, VcsError};
use receipts::{CoverEntry, EntryContent};

use super::sealed_copy::SealedCopy;
use super::sealed_refusal::sealed_refusal;
use super::write_submodule::write_submodule;
use crate::cover::list_gitlinks;

/// Numbers the copies this process makes, so two sealed runs at once never share a folder.
static NEXT_COPY: AtomicU64 = AtomicU64::new(0);

/// Writes `entries` (files with their bytes and executable bit, links with their targets, each clean submodule or
/// nested repository from its folder under `repo_root` as `write_submodule` says) into a new folder
/// `sealed-<pid>-<n>` under `scratch`, and returns it as a `SealedCopy`, which removes it when dropped. The declared
/// submodules are read once from `repo_root`'s index (`list_gitlinks`; an error is an error). A list
/// `sealed_refusal` refuses (a submodule or nested repository with changes not yet committed) is an error with its
/// reason, and nothing is made.
///
/// The copy is then made a git work tree whose index holds what the original's does, so the covered-code hash taken
/// after the run (from the covered code's listing: its tracked entries and its untracked entries that are not
/// ignored) lists the same paths as the hash taken before it, plus anything new the run wrote that is not ignored:
/// files, links and checked-out declared submodules are added (a submodule as a gitlink), a declared submodule not
/// checked out is recorded at its pin, and a nested repository is left untracked, as it is in the original. Each
/// added entry is recorded with its entry's kind (file, executable file, link, nested repository), not the mode
/// `git add` saw on disk: with `core.fileMode` or `core.symlinks` off, Git for Windows' default, the add records an
/// executable file or a link as 100644, and the after hash would differ from the before hash. Any failure after the
/// folder is made removes it.
pub(crate) fn write_sealed_copy(
    entries: &[CoverEntry],
    repo_root: &Path,
    scratch: &Path,
) -> Result<SealedCopy, String> {
    let gitlinks = list_gitlinks(repo_root)?;
    if let Some(reason) = sealed_refusal(entries, &gitlinks) {
        return Err(reason);
    }
    let copy = SealedCopy { root: new_folder(scratch)? };
    let (mut added, mut pinned) = (Vec::new(), Vec::new());
    for entry in entries {
        let pin = gitlinks.get(&entry.path);
        if let Some(kind) = write_entry(&copy.root, repo_root, entry, pin.is_some())? {
            added.push((entry.path.clone(), kind));
        } else if let Some(pin) = pin {
            pinned.push((entry.path.as_str(), Revision(pin.clone())));
        }
    }
    let vcs = GitVcs::default();
    let failed = |err: VcsError| format!("could not make the sealed copy: {err}");
    vcs.make_repository(&copy.root).map_err(failed)?;
    for (path, pin) in &pinned {
        vcs.record_nested_repository(&copy.root, path, pin).map_err(failed)?;
    }
    // `track_paths_with_kinds` takes each path as a file name, never a pattern: `[id].tsx` or `a*b` name only
    // themselves.
    vcs.track_paths_with_kinds(&copy.root, &added).map_err(failed)?;
    Ok(copy)
}

/// A folder under `scratch` that did not exist before this call: `create_dir` fails on an existing one, so a
/// leftover folder of the same name is skipped, never reused.
fn new_folder(scratch: &Path) -> Result<PathBuf, String> {
    let failed = |err: std::io::Error| format!("could not make the sealed copy under {}: {err}", scratch.display());
    fs::create_dir_all(scratch).map_err(failed)?;
    loop {
        let root = scratch.join(format!("sealed-{}-{}", process::id(), NEXT_COPY.fetch_add(1, Ordering::Relaxed)));
        match fs::create_dir(&root) {
            Ok(()) => return Ok(root),
            Err(err) if err.kind() == ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(failed(err)),
        }
    }
}

/// Writes one entry at its path under `root`, making its parent folders, and returns the kind the copy's index
/// records it with, or None when it is not added. A file is written with `set_executable` and a link with
/// `write_link`. A submodule entry is written by `write_submodule` from the same path under `repo_root`, and is added,
/// as a nested repository, only when it is `declared` and now a checkout: adding a nested repository would make it a
/// gitlink, and git cannot add an absent path or a repository with no commit.
fn write_entry(
    root: &Path,
    repo_root: &Path,
    entry: &CoverEntry,
    declared: bool,
) -> Result<Option<RevisionEntryKind>, String> {
    let path = root.join(&entry.path);
    let failed = |err: std::io::Error| format!("could not write {} into the sealed copy: {err}", entry.path);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(failed)?;
    }
    match &entry.content {
        EntryContent::File { executable, bytes, .. } => {
            fs::write(&path, bytes).map_err(failed)?;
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
