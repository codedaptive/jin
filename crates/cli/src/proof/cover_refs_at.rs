//! cover_refs_at: the entries a check covers out of every entry git sees, borrowed, reading a package's manifests
//! through the reader the caller gives.
use checks::{Check, RepoReader};
use receipts::CoverEntry;

use super::{cover_refs_with, package_paths_at};

/// The entries of `entries` that `check` covers, as `cover_refs_with` selects them, borrowed in the given order. The
/// covered-code hash comes from the runners crate; this subset only names which files changed since a receipt, so it
/// must be the set that hash was taken over, which `check_changed` checks before it names any. A package cover is
/// first resolved to its paths by `package_paths_at`, its manifests read through `manifests`, the reader the caller
/// gives: `runners::EntriesReader::at` over a folder read's entries under the repository's top, or
/// `receipts::CommitReader` over a commit. The resolver's error is returned as it is.
pub fn cover_refs_at<'e>(
    manifests: &dyn RepoReader,
    check: &Check,
    entries: &'e [CoverEntry],
) -> Result<Vec<&'e CoverEntry>, String> {
    Ok(cover_refs_with(check, package_paths_at(manifests, check)?.as_deref(), entries))
}
