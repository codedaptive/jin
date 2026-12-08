//! `absent_paths`: every path the folder holds whose file is not in the folder or is left out of it, and why.
//!
//! It starts git and jj, so it has no unit tests; tests/run_check/jj_left_out_key.rs and
//! tests/run_check/pattern_left_out_key.rs prove it.

use std::path::Path;

use ccvcslib::{GitVcs, Vcs};

use super::absence::Absence;
use super::folder_absences::folder_absences;

/// Each path the folder at `repo_root` (the repository's top) holds whose file is not on disk or that the folder's
/// sparse patterns leave out, `/`-separated, with whether the patterns leave it out or it is deleted, sorted by path.
/// It is the same decision `read_folder` keys by: both call `folder_absences`. A `.jj` folder where jj cannot run, or
/// a git folder whose index or patterns cannot be read, is an error, never a deletion.
///
/// In a git folder a path the sparse patterns leave out is `LeftOut` even when its file is on disk (it keys by its
/// index entry, not by that file), so cli refuses it as it refuses one that is not on disk; a tracked file missing
/// inside the patterns, with the skip-worktree bit or without, is `Deleted`.
///
/// In a jj folder `@` is the folder's commit: a path `@` holds outside the patterns is `LeftOut` even when its
/// file is on disk (it keys by `@`, not by that file); a path git tracks that `@` does not hold, or that is missing
/// inside the patterns, is `Deleted`, outside them on disk or not.
///
/// The contract cli's refusal (spec s7, s8) reads: it refuses a `LeftOut` path under a check's `covers` or `also`,
/// and a check's own `jin.toml` or a path under `validation/jin/` left out, as "not checked out", with the fix. A
/// `Deleted` path is never refused: a deletion is the folder's own edit, and the hash has no entry for it (spec s8:
/// git's tree plus the folder's own edits).
pub fn absent_paths(repo_root: &Path) -> Result<Vec<(String, Absence)>, String> {
    let tracked = GitVcs::default().tracked_entries(repo_root).map_err(|err| err.to_string())?;
    Ok(folder_absences(repo_root, &tracked)?.into_iter().map(|entry| (entry.path, entry.absence)).collect())
}
