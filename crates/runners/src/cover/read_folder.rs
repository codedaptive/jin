//! `read_folder`: one read from disk of every entry git sees in a folder, each file keyed by the object id `git add`
//! would store for it.
//!
//! It starts git and reads real files, so it has no unit tests; tests/run_check proves it.

use std::collections::HashSet;
use std::path::Path;

use ccvcslib::{GitVcs, Vcs};

use super::absence::Absence;
use super::added_ids::added_ids;
use super::blob_contents::blob_contents;
use super::folder_absences::folder_absences;
use super::index_ids::index_ids;
use super::left_out_contents::left_out_contents;
use super::list_folder::list_folder;
use super::list_gitlinks::list_gitlinks;
use super::read_entry::read_entry;
use super::unseen_paths::unseen_paths;
use super::FolderRead;

/// Every entry git sees in the folder at `repo_root`, tracked or untracked and not ignored, read from disk and sorted
/// by path, and every path git tracks there.
///
/// A file read from disk keys by the object id `git add` would store for it, with empty bytes (spec s8). So a checkout
/// whose bytes differ from the stored blob only by git's conversions (CRLF line ends) hashes as the commit does: an
/// unchanged tracked file by its index id, a changed or untracked one by the id of its filtered bytes from ccvcslib's
/// `uncommitted_paths`. git hashes those paths following links, so a changed or untracked dangling link, or a link to
/// a folder, makes that call fail; then no file has git's id, since an index id alone would key a changed file by its
/// stale content, and every plain file read from disk keys by the blob id of its own bytes, streamed and never held
/// (so a CRLF checkout keys by its bytes, not as the commit does), except a link checked out as a plain file (off
/// unix), which keys as that link. Links and directories take no id; a left-out path's
/// content keys by the id its index entry or jj's working-copy commit holds.
///
/// A listed path no longer on disk is left out of the entries, with two exceptions. A path the index holds as a
/// gitlink, a submodule whose folder is absent, keys by its pin. A path the folder's sparse patterns leave out, as
/// `folder_absences` decides (the same decision `absent_paths` returns, which cli's refusal is to read), keys by what
/// the folder holds for it: in a git folder by its index entry (commit plus any staged change) even when its file is
/// on disk, so an edit there does not key it, and in a jj workspace a path outside its patterns by jj's working-copy
/// commit, which also adds such a path git does not list. So a sparse folder and a full one give the same entries. A
/// path with only the skip-worktree bit set (no pattern leaves it out) whose file is on disk is read as it stands,
/// by the blob id of its bytes (`unseen_paths`): git status does not look at it, so its index id may be stale. A
/// tracked path missing inside the patterns, bit or not, and in a jj workspace a path its working-copy commit does not
/// hold, inside the patterns or out, is a deletion, the folder's own edit, and is not an entry, even when its file is
/// on disk outside the patterns, so its bytes are never keyed by its index id; a gitlink still keys by its pin.
///
/// A directory is a declared submodule when the index holds it as a gitlink. A directory's commit and changes are read
/// only when it is the top of its own repository; a declared one that is not keys by the commit its gitlink pins, with
/// no changes, when its folder is empty, and is an error when it holds anything.
///
/// A `.jj` folder where jj cannot run is an error, never a deletion. Each error says what could not be read and why.
///
/// `repo_root` must be the repository's top folder: the listed paths are relative to the repository top.
///
/// A read is a moment. Each run takes its own read before it and after it (spec s8, "The code must have stood
/// still"), so a read is shared only by read-only callers (cli's), never across runs.
pub fn read_folder(repo_root: &Path) -> Result<FolderRead, String> {
    let (paths, kinds, tracked) =
        list_folder(repo_root).map_err(|err| format!("could not list the folder's files: {err}"))?;
    let gitlinks = list_gitlinks(repo_root).map_err(|err| format!("could not list the folder's submodules: {err}"))?;
    let absent = folder_absences(repo_root, &tracked)
        .map_err(|err| format!("could not tell which paths are absent from the folder: {err}"))?;
    let unseen = unseen_paths(&tracked, &absent);
    let deleted: HashSet<String> =
        absent.iter().filter(|entry| entry.absence == Absence::Deleted).map(|entry| entry.path.clone()).collect();
    let mut from_commit = Vec::new();
    let mut from_index = Vec::new();
    for entry in absent.into_iter().filter(|entry| entry.absence == Absence::LeftOut) {
        match entry.id {
            Some(id) => from_commit.push((entry.path, entry.kind, id)),
            None => from_index.push((entry.path, entry.kind)),
        }
    }
    let vcs = GitVcs::default();
    let index =
        index_ids(&vcs.index_entries(repo_root).map_err(|err| format!("could not read the folder's index: {err}"))?)?;
    let mut indexed = blob_contents(repo_root, &from_commit).map_err(|err| {
        format!("could not read the paths left out of the folder from jj's working-copy commit: {err}")
    })?;
    indexed.extend(
        left_out_contents(repo_root, &from_index, &index)
            .map_err(|err| format!("could not read the index entries of the files left out of the folder: {err}"))?,
    );
    let mut ids = added_ids(index, vcs.uncommitted_paths(repo_root).ok(), &unseen)?;
    let mut entries = Vec::with_capacity(paths.len());
    for path in &paths {
        let key = path.strip_suffix('/').unwrap_or(path);
        let pin = gitlinks.get(key).map(String::as_str);
        if pin.is_none() && deleted.contains(key) {
            continue;
        }
        entries.extend(read_entry(
            repo_root,
            path,
            pin,
            kinds.get(key).copied(),
            indexed.remove(key),
            ids.remove(key),
            true,
        )?);
    }
    // What is still in `indexed` is a path jj's working-copy commit holds outside the patterns that git does not list.
    for (path, content) in indexed {
        let pin = gitlinks.get(&path).map(String::as_str);
        let id = ids.remove(&path);
        entries.extend(read_entry(repo_root, &path, pin, kinds.get(&path).copied(), Some(content), id, true)?);
    }
    // Stripping a nested repository's trailing '/' can move it in the order: "a/" sorts after "a.txt", "a" before.
    entries.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(FolderRead { entries, tracked: kinds.keys().cloned().collect(), root: repo_root.to_path_buf() })
}
