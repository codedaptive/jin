//! cover_of_at: the entries a check covers out of every entry git sees, owned, reading a package's manifests through
//! the reader the caller gives.
use checks::{Check, RepoReader};
use receipts::CoverEntry;

use super::cover_refs_at;

/// An owned copy of `cover_refs_at`'s subset of `entries` for `check`, in the given order, with its error as it is.
pub fn cover_of_at(
    manifests: &dyn RepoReader,
    check: &Check,
    entries: &[CoverEntry],
) -> Result<Vec<CoverEntry>, String> {
    Ok(cover_refs_at(manifests, check, entries)?.into_iter().cloned().collect())
}
