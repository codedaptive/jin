//! `absent_paths`: every path the folder holds whose file is not in the folder, and why.
//!
//! It starts git and jj, so it has no unit tests; tests/run_check/jj_left_out_key.rs proves it.

use std::path::Path;

use ccvcslib::{GitVcs, Vcs};

use super::absence::Absence;
use super::folder_absences::folder_absences;

/// Each path the folder at `repo_root` (the repository's top) holds whose file is not on disk, `/`-separated, with
/// whether the folder's sparse patterns leave it out or it is deleted, sorted by path. It is the same decision
/// `read_folder` keys by: both call `folder_absences`. A `.jj` folder where jj cannot run is an error, never a
/// deletion.
///
/// In a jj folder `@` is the folder's commit: a path `@` holds outside the patterns whose file is not on disk is
/// `LeftOut`; a path git tracks that `@` does not hold, or that is missing inside the patterns, is `Deleted`.
///
/// The contract cli's refusal (spec s7, s8) reads: it refuses a `LeftOut` path under a check's `covers` or `also`,
/// and a check's own `jin.toml` or a path under `validation/jin/` left out, as "not checked out", with the fix. A
/// `Deleted` path is never refused: a deletion is the folder's own edit, and the hash has no entry for it (spec s8:
/// git's tree plus the folder's own edits).
pub fn absent_paths(repo_root: &Path) -> Result<Vec<(String, Absence)>, String> {
    let tracked = GitVcs::default().tracked_entries(repo_root).map_err(|err| err.to_string())?;
    Ok(folder_absences(repo_root, &tracked)?.into_iter().map(|entry| (entry.path, entry.absence)).collect())
}
