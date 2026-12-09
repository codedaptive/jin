//! `covered_code_and_package_in`: a check's covered code and the package paths hashed, from one folder read.

use checks::Check;

use super::{covered_hash_and_package_in, CoveredCode, FolderRead};

/// The `CoveredCode` of `check` from `folder` (all of the read's entries, and the hash of the ones the check covers),
/// with the paths its package cover resolved to: `covered_hash_and_package_in`'s hash and paths, with the read's
/// entries. The package is resolved once and the hash is taken over exactly those paths, so a manifest edit cannot
/// split the hash from the paths. The list is empty for a repository or paths cover. Its only error is the per-check
/// one: a package cover that cannot be resolved.
pub fn covered_code_and_package_in(folder: &FolderRead, check: &Check) -> Result<(CoveredCode, Vec<String>), String> {
    let (hash, package) = covered_hash_and_package_in(folder, check)?;
    Ok((CoveredCode { entries: folder.entries.clone(), hash }, package))
}
