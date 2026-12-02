//! `read_covered_code`: a check's folder read from disk, and the hash of what the check covers in it.
//!
//! It starts git and reads real files, so it has no unit tests; tests/run_check proves it.

use std::path::Path;

use checks::Check;

use super::absence::Absence;
use super::blob_contents::blob_contents;
use super::covered_hash::covered_hash;
use super::folder_absences::folder_absences;
use super::left_out_contents::left_out_contents;
use super::list_folder::list_folder;
use super::list_gitlinks::list_gitlinks;
use super::read_entry::read_entry;
use super::CoveredCode;

/// Every entry git sees in the folder at `repo_root`, tracked or untracked and not ignored, read from disk and sorted
/// by path, and the covered-code hash of those `check` covers.
///
/// A listed path no longer on disk is left out of the entries, with two exceptions. A path the index holds as a
/// gitlink, a submodule whose folder is absent, keys by its pin. A path the folder's sparse patterns leave out, as
/// `folder_absences` decides (the same decision `absent_paths` returns, which cli's refusal is to read), keys by what
/// the folder holds for it: in a git folder a skip-worktree path by its index entry, and in a jj workspace a path
/// outside its patterns by jj's working-copy commit, which also adds such a path git does not list. So a sparse folder
/// and a full one give the same hash. A tracked path missing inside the patterns, and in a jj workspace a path its
/// working-copy commit does not hold, inside the patterns or out, is a deletion, the folder's own edit, and is not
/// hashed.
///
/// A directory is a declared submodule when the index holds it as a gitlink. A directory's commit and changes are read
/// only when it is the top of its own repository; a declared one that is not keys by the commit its gitlink pins, with
/// no changes, when its folder is empty, and is an error when it holds anything.
///
/// A `.jj` folder where jj cannot run is an error, never a deletion. Each error says what could not be read and why;
/// a package cover that cannot be resolved is an error too.
///
/// `repo_root` must be the repository's top folder: the listed paths are relative to the repository top, and a
/// package cover takes its folder from `check.file`, a repository-relative path.
pub fn read_covered_code(check: &Check, repo_root: &Path) -> Result<CoveredCode, String> {
    let (paths, kinds, tracked) =
        list_folder(repo_root).map_err(|err| format!("could not list the folder's files: {err}"))?;
    let gitlinks = list_gitlinks(repo_root).map_err(|err| format!("could not list the folder's submodules: {err}"))?;
    let absent = folder_absences(repo_root, &tracked)
        .map_err(|err| format!("could not tell which paths are absent from the folder: {err}"))?;
    let mut from_commit = Vec::new();
    let mut from_index = Vec::new();
    for entry in absent.into_iter().filter(|entry| entry.absence == Absence::LeftOut) {
        match entry.id {
            Some(id) => from_commit.push((entry.path, entry.kind, id)),
            None => from_index.push((entry.path, entry.kind)),
        }
    }
    let mut indexed = blob_contents(repo_root, &from_commit).map_err(|err| {
        format!("could not read the paths left out of the folder from jj's working-copy commit: {err}")
    })?;
    indexed.extend(
        left_out_contents(repo_root, &from_index)
            .map_err(|err| format!("could not read the index entries of the files left out of the folder: {err}"))?,
    );
    let mut entries = Vec::with_capacity(paths.len());
    for path in &paths {
        let key = path.strip_suffix('/').unwrap_or(path);
        let pin = gitlinks.get(key).map(String::as_str);
        entries.extend(read_entry(repo_root, path, pin, kinds.get(key).copied(), indexed.remove(key))?);
    }
    // What is still in `indexed` is a path jj's working-copy commit holds outside the patterns that git does not list.
    for (path, content) in indexed {
        let pin = gitlinks.get(&path).map(String::as_str);
        entries.extend(read_entry(repo_root, &path, pin, kinds.get(&path).copied(), Some(content))?);
    }
    // Stripping a nested repository's trailing '/' can move it in the order: "a/" sorts after "a.txt", "a" before.
    entries.sort_by(|left, right| left.path.cmp(&right.path));
    let hash = covered_hash(&entries, check)?;
    Ok(CoveredCode { entries, hash })
}
