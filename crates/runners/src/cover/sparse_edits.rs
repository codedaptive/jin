//! `sparse_edits`: the folder's own edits that git status cannot tell apart in a sparse or skip-worktree folder.
//!
//! It starts git and reads real files, so it has no unit tests; tests/run_check/sparse_clean.rs proves it.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::Path;

use ccvcslib::{GitVcs, IndexEntry, Revision, RevisionEntryKind, Vcs};

use super::disk_executable::disk_executable;
use super::exec_bit_git_reads::exec_bit_git_reads;
use super::head_commit::head_commit;

/// A path's object id (lowercase hex) and kind, as the index or a commit holds it.
type Held = (String, RevisionEntryKind);

/// The edits of the folder at `repo_root` (the repository's top) that git status cannot tell apart (spec s7), in the
/// order given: each `left_out_dirty` path (one the sparse patterns leave out that git lists as dirty) whose
/// lowest-stage index entry, id and kind, differs from HEAD's entry for it, a staged change (with no commit at HEAD
/// every such path counts); then each `unseen` path (a bit-only skip-worktree path, on disk or deleted, that git
/// status does not look at) whose file differs from its index entry. A left-out path dirty only on disk matches HEAD
/// and is not listed.
///
/// An unseen path whose file is not on disk is an edit: a bit-only deletion, which git status does not show. Any
/// other unseen path counts unless it is a plain file whose kind matches its index kind (by the exec bit where the
/// disk keeps one and core.fileMode is on) and whose blob id, streamed from its bytes, equals its index id. So a link,
/// a folder or a path with no index entry always counts, and git's conversions (CRLF line ends) can make an unchanged
/// file count: that costs a rerun of the check, never a wrong answer. With both lists empty nothing runs. An index,
/// HEAD or file that cannot be read is an error naming what could not be read.
pub(crate) fn sparse_edits(
    repo_root: &Path,
    left_out_dirty: &[String],
    unseen: &[String],
) -> Result<Vec<String>, String> {
    if left_out_dirty.is_empty() && unseen.is_empty() {
        return Ok(Vec::new());
    }
    let vcs = GitVcs::default();
    let entries = vcs.index_entries(repo_root).map_err(|err| format!("could not read the index: {err}"))?;
    let index = lowest_entries(&entries);
    let mut edits = staged(&vcs, repo_root, left_out_dirty, &index)?;
    if unseen.is_empty() {
        return Ok(edits);
    }
    let file_mode = vcs
        .file_kind_settings(repo_root)
        .map_err(|err| format!("could not read the folder's git settings: {err}"))?
        .file_mode;
    for path in unseen {
        if file_differs(repo_root, path, index.get(path), file_mode)? {
            edits.push(path.clone());
        }
    }
    Ok(edits)
}

/// Each UTF-8 path of `entries` with the id and kind of its lowest-stage entry.
fn lowest_entries(entries: &[IndexEntry]) -> BTreeMap<String, Held> {
    let mut lowest: BTreeMap<String, (u8, Held)> = BTreeMap::new();
    for entry in entries {
        let Some(path) = entry.path.to_str() else { continue };
        if lowest.get(path).is_none_or(|(stage, _)| entry.stage < *stage) {
            lowest.insert(path.to_owned(), (entry.stage, (entry.id.0.clone(), entry.kind)));
        }
    }
    lowest.into_iter().map(|(path, (_, held))| (path, held)).collect()
}

/// The `paths` whose `index` entry differs from HEAD's; HEAD is read only when there is a path to compare.
fn staged(
    vcs: &GitVcs,
    repo_root: &Path,
    paths: &[String],
    index: &BTreeMap<String, Held>,
) -> Result<Vec<String>, String> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let head = head_commit(repo_root).map_err(|err| format!("could not read HEAD: {err}"))?;
    let committed: BTreeMap<String, Held> = if head.is_empty() {
        BTreeMap::new()
    } else {
        let entries = vcs
            .files_at_revision(repo_root, &Revision(head.clone()))
            .map_err(|err| format!("could not list HEAD's commit {head}: {err}"))?;
        entries.into_iter().map(|entry| (entry.path.clone(), (entry.id.clone(), entry.kind()))).collect()
    };
    Ok(paths.iter().filter(|path| index.get(*path) != committed.get(*path)).cloned().collect())
}

/// Whether the file at `path` differs from `indexed`, its index entry, as `sparse_edits` says; the disk's exec bit is
/// compared only when `file_mode`, the folder's core.fileMode, is on.
fn file_differs(repo_root: &Path, path: &str, indexed: Option<&Held>, file_mode: bool) -> Result<bool, String> {
    let Some((id, kind)) = indexed else { return Ok(true) };
    let full = repo_root.join(path);
    let cannot = |err: std::io::Error| format!("could not read {path}: {err}");
    let meta = match std::fs::symlink_metadata(&full) {
        Ok(meta) => meta,
        // A bit-only deletion: git status does not show it, so this is where it counts.
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(true),
        Err(err) => return Err(cannot(err)),
    };
    let executable = match kind {
        RevisionEntryKind::File => false,
        RevisionEntryKind::ExecutableFile => true,
        _ => return Ok(true),
    };
    if !meta.is_file() || exec_bit_git_reads(file_mode, disk_executable(&meta)).is_some_and(|disk| disk != executable) {
        return Ok(true);
    }
    let mut file = std::fs::File::open(&full).map_err(cannot)?;
    Ok(receipts::blob_id_from_reader(&mut file, meta.len()).map_err(cannot)? != *id)
}
