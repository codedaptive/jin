//! `covered_code_in`: a check's covered code taken from one folder read.

use checks::Check;

use super::covered_code_and_package_in::covered_code_and_package_in;
use super::{CoveredCode, FolderRead};

/// The `CoveredCode` of `check` from `folder`: all of the read's entries, and the hash of the ones the check covers.
/// Its only error is a package cover that cannot be resolved, which is per check; a path the check does not cover
/// never makes it fail. A package cover resolves in this order: its `package`, then the run command's `-p` or
/// `--package`, then the folder of its `--manifest-path`, else the nearest package at or above `check.file`. A read
/// is a moment: each run takes its own read before it and after it, so one read is not shared across runs (spec s8).
/// A caller that needs only the hash uses `covered_hash_in`; one that needs the hash and the package paths it was taken
/// over uses `covered_hash_and_package_in`, or `covered_code_and_package_in` when it also needs the entries.
pub fn covered_code_in(folder: &FolderRead, check: &Check) -> Result<CoveredCode, String> {
    covered_code_and_package_in(folder, check).map(|(covered, _)| covered)
}
