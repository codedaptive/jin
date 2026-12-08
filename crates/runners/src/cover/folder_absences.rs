//! `folder_absences`: every path the folder holds whose file is not on disk, or whose file the folder's sparse
//! patterns leave out, and why.
//!
//! It starts git and jj, so it has no unit tests; tests/run_check/jj_left_out_key.rs, tests/run_check/left_out_key.rs
//! and tests/run_check/pattern_left_out_key.rs prove it. Its per-path decision, `absence_of`, has its own.

use std::collections::HashSet;
use std::io::ErrorKind;
use std::path::Path;

use ccvcslib::{GitVcs, Revision, TrackedEntry, Vcs, WorkTreeState};

use super::absence::Absence;
use super::absence_of::absence_of;
use super::absent_entry::AbsentEntry;
use super::in_sparse_patterns::in_sparse_patterns;
use super::jj_sparse::jj_sparse;

/// The absent paths of the folder at `repo_root` (the repository's top), whose git `tracked` entries are given, sorted
/// by path, each listed once. This is the one decision both `read_folder` (what it keys by the commit or the
/// index) and `absent_paths` (what cli's refusal is to read) use, so the hash and the refusal are to see the same paths
/// (spec s8: a path the patterns leave out is hashed as the folder's commit or index holds it, and a tracked path
/// missing inside the patterns is a deletion, the folder's own edit).
///
/// In a git folder (no `.jj`) the sparse patterns are asked only when the index holds a skip-worktree entry
/// (ccvcslib's `is_sparse`): the patterns file outlives `git sparse-checkout disable`, which clears every bit, so read
/// alone it would leave out paths a full checkout holds. Then each tracked path the patterns leave out
/// (`sparse_leaves_out`, git's own pattern rules) is `LeftOut` with no id, whether or not its file is on disk, and
/// keys by its index entry (commit plus any staged change), so an edit on disk outside the patterns does not key it.
/// Inside the patterns a path with only the skip-worktree bit is read as it stands when its file is on disk (it is
/// not absent) and is a deletion when it is not; a missing file is a deletion.
///
/// In a jj workspace the folder's commit is its working-copy commit `@`, which already holds the folder's own edits.
/// Left out is each path `@`'s tree holds outside the workspace's sparse patterns, with its kind and object id from the
/// tree, whether or not its file is on disk, so an edit on disk outside the patterns does not key it. Deleted is each
/// git tracked entry not checked out that is inside the patterns or that `@` does not hold: a path `@` does not hold
/// is deleted, inside the patterns or out. With a pattern `.` every path is inside the patterns, so nothing is left
/// out and the tree is not read. A path that is not UTF-8 is dropped, since no cover item can name it.
///
/// A `.jj` folder where jj cannot run, a tree that cannot be read, an index or patterns file that cannot be read, or,
/// in a git folder, a path whose presence on disk cannot be looked at is an error of the whole call, naming the path,
/// never a guess: guessing "left out" could key a deleted file as present, and guessing "not left out" could run a
/// check without its files ("could not finish" is never a pass).
pub(crate) fn folder_absences(repo_root: &Path, tracked: &[TrackedEntry]) -> Result<Vec<AbsentEntry>, String> {
    let jj = jj_sparse(repo_root).map_err(|err| format!("could not read the jj workspace's sparse patterns: {err}"))?;
    let (left_out, held) = match &jj {
        Some((patterns, commit)) => jj_outside(repo_root, patterns, commit)?,
        None => (Vec::new(), HashSet::new()),
    };
    let patterns = jj.as_ref().map(|(patterns, _)| patterns.as_slice());
    let vcs = GitVcs::default();
    let sparse = patterns.is_none()
        && vcs.is_sparse(repo_root).map_err(|err| format!("could not tell whether the folder is sparse: {err}"))?;
    let mut absent = Vec::new();
    for entry in tracked {
        let Some(path) = entry.path.to_str() else { continue };
        let absence = match patterns {
            Some(patterns) => match absence_of(path, entry.state, Some(patterns), false, false) {
                // Outside a jj workspace's patterns: `@`'s tree lists the path when it holds it, else it is deleted.
                Some(Absence::LeftOut) if held.contains(path) => continue,
                Some(Absence::LeftOut) => Some(Absence::Deleted),
                absence => absence,
            },
            None => git_absence(&vcs, repo_root, path, entry.state, sparse)?,
        };
        if let Some(absence) = absence {
            absent.push(AbsentEntry { path: path.to_owned(), absence, kind: entry.kind, id: None });
        }
    }
    absent.extend(left_out);
    absent.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(absent)
}

/// The absence of tracked `path` in a git folder whose work-tree `state` git reports: the patterns are asked only when
/// the folder is `sparse`, and the disk is looked at only for a path with the skip-worktree bit they do not leave out.
fn git_absence(
    vcs: &GitVcs,
    repo_root: &Path,
    path: &str,
    state: WorkTreeState,
    sparse: bool,
) -> Result<Option<Absence>, String> {
    let leaves_out = sparse
        && vcs
            .sparse_leaves_out(repo_root, path)
            .map_err(|err| format!("could not tell whether the sparse patterns leave out {path}: {err}"))?;
    let on_disk = !leaves_out && matches!(state, WorkTreeState::LeftOut) && on_disk(repo_root, path)?;
    Ok(absence_of(path, state, None, leaves_out, on_disk))
}

/// The paths `commit` (the workspace's `@`) holds outside `patterns`: each as left out, with its kind and object id
/// from the tree, whether or not its file is on disk, and every one of them as a set. With a pattern `.` both are empty
/// and the tree is not read.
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
