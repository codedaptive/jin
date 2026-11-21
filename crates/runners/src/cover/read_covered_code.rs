//! `read_covered_code`: a check's folder read from disk, and the hash of what the check covers in it.
//!
//! It starts git and reads real files, so it has no unit tests; tests/run_check proves it.

use std::path::Path;

use checks::Check;

use super::covered_hash::covered_hash;
use super::list_folder::list_folder;
use super::read_entry::read_entry;
use super::CoveredCode;

/// Every entry git sees in the folder at `repo_root`, tracked or untracked and not ignored, read from disk in path
/// order (a listed path no longer on disk is left out), and the covered-code hash of those `check` covers. Each
/// error says what could not be read and why.
pub fn read_covered_code(check: &Check, repo_root: &Path) -> Result<CoveredCode, String> {
    let paths = list_folder(repo_root).map_err(|err| format!("could not list the folder's files: {err}"))?;
    let mut entries = Vec::with_capacity(paths.len());
    for path in &paths {
        entries.extend(read_entry(repo_root, path)?);
    }
    let hash = covered_hash(&entries, check);
    Ok(CoveredCode { entries, hash })
}
