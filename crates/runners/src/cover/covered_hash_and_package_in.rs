//! `covered_hash_and_package_in`: a check's covered-code hash and the package paths hashed, from one folder read.

use checks::Check;

use super::covered_hash_over::covered_hash_over;
use super::package_paths::package_paths;
use super::{EntriesReader, FolderRead};

/// The hash `covered_hash_in(folder, check)` gives, with the paths its package cover resolved to, as
/// `covered_code_and_package_in(folder, check)?.1` gives them, for read-only callers such as status that need both.
/// The package is resolved once, reading manifests through `EntriesReader::at` with the read's `root`, and the hash is
/// taken over exactly those paths. It borrows the read: none of its entries is copied. The list is empty for a
/// repository or paths cover. Its only error is the per-check one: a package cover that cannot be resolved.
pub fn covered_hash_and_package_in(folder: &FolderRead, check: &Check) -> Result<(String, Vec<String>), String> {
    let package = package_paths(&EntriesReader::at(&folder.root, &folder.entries), check)?;
    let hash = covered_hash_over(&folder.entries, check, &package);
    Ok((hash, package))
}
