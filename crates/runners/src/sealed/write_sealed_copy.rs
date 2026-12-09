//! `write_sealed_copy`: every entry git sees, as read for the before hash, written out into a new scratch folder
//! for a sealed run (spec s8).
//!
//! No sibling unit tests: it writes real files and starts git, so the zone integration tests in `tests/run_check`
//! (sealed_versions.rs, sealed_submodule.rs) prove it on unix. Its pure part, `sealed_refusal`, has its own.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

use ccvcslib::{GitVcs, Revision, Vcs, VcsError};
use receipts::{CoverEntry, EntryContent};

use super::sealed_copy::SealedCopy;
use super::sealed_refusal::sealed_refusal;
use super::stored_files::stored_files;
use super::write_entry::write_entry;
use crate::cover::{left_out_paths, list_gitlinks};

/// Numbers the copies this process makes, so two sealed runs at once never share a folder.
static NEXT_COPY: AtomicU64 = AtomicU64::new(0);

/// Writes `entries` (files with their executable bit, from their held bytes or, holding only their id, from the
/// original or its stored blob; links with their targets; each clean submodule or nested repository from its folder
/// under `repo_root`; all as `write_entry` says) into a new folder `sealed-<pid>-<n>` under `scratch`, and returns it
/// as a `SealedCopy`, which removes it when dropped. The declared submodules are read once from `repo_root`'s index
/// (`list_gitlinks`; an error is an error), the paths the folder's sparse patterns leave out once (`left_out_paths`;
/// an error is an error), and the blobs of the id-only files left out or not on disk in one git read
/// (`stored_files`). The entries do not carry the left-out set their read used, so `left_out_paths` is a second
/// lookup, taken after that read. A list `sealed_refusal` refuses (a submodule or nested repository with changes not
/// yet committed) is an error with its reason, and nothing is made.
///
/// The copy is then made a git work tree whose index holds what the original's does, so the covered-code hash taken
/// after the run (from the covered code's listing: its tracked entries and its untracked entries that are not
/// ignored) lists the same paths as the hash taken before it, plus anything new the run wrote that is not ignored:
/// files, links and checked-out declared submodules are added (a submodule as a gitlink), a declared submodule not
/// checked out is recorded at the commit its entry keys by, and a nested repository is left untracked, as it is in the original. Each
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
    let left_out = left_out_paths(repo_root)
        .map_err(|err| format!("could not tell which paths are left out of the folder for the sealed copy: {err}"))?;
    let mut stored = stored_files(entries, repo_root, &left_out)?;
    let copy = SealedCopy { root: new_folder(scratch)? };
    let (mut added, mut pinned) = (Vec::new(), Vec::new());
    for entry in entries {
        let declared = gitlinks.contains_key(&entry.path);
        if let Some(kind) = write_entry(&copy.root, repo_root, entry, declared, &mut stored)? {
            added.push((entry.path.clone(), kind));
        } else if let (true, EntryContent::Submodule { commit, .. }) = (declared, &entry.content) {
            // The commit the entry keys by: in a jj workspace a left-out submodule's is `@`'s, which the index's
            // gitlink can lag.
            pinned.push((entry.path.as_str(), Revision(commit.clone())));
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
