//! `covered_code_and_package_in`: a check's covered code and the package paths hashed, from one folder read.

use checks::Check;

use super::covered_hash_over::covered_hash_over;
use super::package_paths::package_paths;
use super::{CoveredCode, EntriesReader, FolderRead};

/// The `CoveredCode` of `check` from `folder` (all of the read's entries, and the hash of the ones the check covers),
/// with the paths its package cover resolved to. The package is resolved once, reading manifests through
/// `EntriesReader::at` with the read's `root`, and the hash is taken over exactly those paths, so a manifest edit
/// cannot split the hash from the paths. The list is empty for a repository or paths cover. Its only error is the
/// per-check one: a package cover that cannot be resolved.
pub fn covered_code_and_package_in(folder: &FolderRead, check: &Check) -> Result<(CoveredCode, Vec<String>), String> {
    let package = package_paths(&EntriesReader::at(&folder.root, &folder.entries), check)?;
    let hash = covered_hash_over(&folder.entries, check, &package);
    Ok((CoveredCode { entries: folder.entries.clone(), hash }, package))
}
