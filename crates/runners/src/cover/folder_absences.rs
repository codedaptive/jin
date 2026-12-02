//! `folder_absences`: every path the folder holds whose file is not on disk, and why.
//!
//! It starts git and jj, so it has no unit tests; tests/run_check/jj_left_out_key.rs and
//! tests/run_check/left_out_key.rs prove it. Its git-side decision, `absence_of`, has its own.

use std::collections::HashSet;
use std::io::ErrorKind;
use std::path::Path;

use ccvcslib::{GitVcs, Revision, TrackedEntry, Vcs};

use super::absence::Absence;
use super::absence_of::absence_of;
use super::absent_entry::AbsentEntry;
use super::in_sparse_patterns::in_sparse_patterns;
use super::jj_sparse::jj_sparse;

/// The absent paths of the folder at `repo_root` (the repository's top), whose git `tracked` entries are given, sorted
/// by path, each listed once. This is the one decision both `read_covered_code` (what it keys by the commit or the
/// index) and `absent_paths` (what cli's refusal is to read) use, so the hash and the refusal are to see the same paths
/// (spec s8: a path the patterns leave out is hashed as the folder's commit holds it, and a tracked path missing inside
/// the patterns is a deletion, the folder's own edit).
///
/// In a git folder (no `.jj`) each tracked entry that is not checked out is absent: skip-worktree, which sparse
/// checkout sets, is left out and keys by its index entry; a missing file is a deletion.
///
/// In a jj workspace the folder's commit is its working-copy commit `@`, which already holds the folder's own edits.
/// Left out is each path `@`'s tree holds outside the workspace's sparse patterns whose file is not on disk, with its
/// kind and object id from the tree. Deleted is each git tracked entry not checked out that is inside the patterns or
/// that `@` does not hold: a path `@` does not hold is deleted, inside the patterns or out. With a pattern `.` every
/// path is inside the patterns, so nothing is left out and the tree is not read. A path that is not UTF-8 is dropped,
/// since no cover item can name it.
///
/// A `.jj` folder where jj cannot run, a tree that cannot be read, or a path whose presence on disk cannot be looked
/// at is an error, never a deletion.
pub(crate) fn folder_absences(repo_root: &Path, tracked: &[TrackedEntry]) -> Result<Vec<AbsentEntry>, String> {
    let jj = jj_sparse(repo_root).map_err(|err| format!("could not read the jj workspace's sparse patterns: {err}"))?;
    let (left_out, held) = match &jj {
        Some((patterns, commit)) => jj_outside(repo_root, patterns, commit)?,
        None => (Vec::new(), HashSet::new()),
    };
    let patterns = jj.as_ref().map(|(patterns, _)| patterns.as_slice());
    let mut absent: Vec<AbsentEntry> = tracked
        .iter()
        .filter_map(|entry| {
            let path = entry.path.to_str()?;
            let absence = match absence_of(path, entry.state, patterns)? {
                // Outside a jj workspace's patterns: `@`'s tree lists the path when it holds it, else it is deleted.
                Absence::LeftOut if patterns.is_some() && held.contains(path) => return None,
                Absence::LeftOut if patterns.is_some() => Absence::Deleted,
                absence => absence,
            };
            Some(AbsentEntry { path: path.to_owned(), absence, kind: entry.kind, id: None })
        })
        .collect();
    absent.extend(left_out);
    absent.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(absent)
}

/// The paths `commit` (the workspace's `@`) holds outside `patterns`: those whose file is not on disk as left out, with
/// their kind and object id from the tree, and every one of them as a set. With a pattern `.` both are empty and the
/// tree is not read.
fn jj_outside(
    repo_root: &Path,
    patterns: &[String],
    commit: &Revision,
) -> Result<(Vec<AbsentEntry>, HashSet<String>), String> {
    if patterns.iter().any(|pattern| pattern == ".") {
        return Ok((Vec::new(), HashSet::new()));
    }
    let entries = GitVcs::default()
        .files_at_revision(repo_root, commit)
        .map_err(|err| format!("could not list jj's working-copy commit {}: {err}", commit.0))?;
    let mut left_out = Vec::new();
    let mut held = HashSet::new();
    for entry in entries {
        if in_sparse_patterns(&entry.path, patterns) {
            continue;
        }
        held.insert(entry.path.clone());
        if on_disk(repo_root, &entry.path)? {
            continue;
        }
        let kind = entry.kind();
        left_out.push(AbsentEntry { path: entry.path, absence: Absence::LeftOut, kind, id: Some(entry.id) });
    }
    Ok((left_out, held))
}

/// Whether `path` is on disk under `repo_root`, a link counted as itself; an error other than not found is an error.
fn on_disk(repo_root: &Path, path: &str) -> Result<bool, String> {
    match std::fs::symlink_metadata(repo_root.join(path)) {
        Ok(_) => Ok(true),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(false),
        Err(err) => Err(format!("could not look at {path}: {err}")),
    }
}
