//! `covered_hash`: the covered-code hash of a folder's entries for one check.

use checks::{Check, RepoReader};
use receipts::CoverEntry;

use super::covered_hash_over::covered_hash_over;
use super::package_paths::package_paths;

/// `covered_hash_over` the entries, with a package cover first resolved by `package_paths`, reading package manifests
/// through `reader` (a reader over all of `entries`); its error is returned as it is. `entries` are one folder read's,
/// so every check hashed from that read sees the same folder.
pub(crate) fn covered_hash(entries: &[CoverEntry], reader: &dyn RepoReader, check: &Check) -> Result<String, String> {
    Ok(covered_hash_over(entries, check, &package_paths(reader, check)?))
}
