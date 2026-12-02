//! `covered_code_in`: a check's covered code taken from one folder read.

use checks::Check;

use super::covered_hash_in::covered_hash_in;
use super::{CoveredCode, FolderRead};

/// The `CoveredCode` of `check` from `folder`: all of the read's entries, and the hash of the ones the check covers.
/// Its only error is a package cover that cannot be resolved, which is per check; a path the check does not cover
/// never makes it fail. A package cover resolves in this order: its `package`, then the run command's `-p` or
/// `--package`, then the folder of its `--manifest-path`, else the nearest package at or above `check.file`. A read
/// is a moment: a run's before-hash comes from a read at that check's own start, never from one shared across runs.
/// A caller that needs only the hash uses `covered_hash_in`.
pub fn covered_code_in(folder: &FolderRead, check: &Check) -> Result<CoveredCode, String> {
    let hash = covered_hash_in(folder, check)?;
    Ok(CoveredCode { entries: folder.entries.clone(), hash })
}
