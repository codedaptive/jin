//! `read_covered_code`: a check's folder read from disk, and the hash of what the check covers in it.
//!
//! It starts git and reads real files, so it has no unit tests; tests/run_check proves it.

use std::path::Path;

use checks::Check;

use super::{covered_code_in, read_folder, CoveredCode};

/// `read_folder` then `covered_code_in`, so the two cannot disagree. `repo_root` must be the repository's top folder;
/// a run that is not given its before-read (`RunOptions::before`) reads it at its own start.
pub fn read_covered_code(check: &Check, repo_root: &Path) -> Result<CoveredCode, String> {
    covered_code_in(&read_folder(repo_root)?, check)
}
