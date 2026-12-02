use std::collections::BTreeSet;
use std::path::Path;

use crate::directory::read_directory;
use crate::receipt::{shared_scope, StoredReceipt};

use super::{refused_line, store_receipts, StoreIndex};

/// Builds the index from what is on disk: every receipt in the shared directory, in the directory, with the scope
/// its own text gives (`shared_scope`: `Only` for an only receipt, `Reach` for a reach receipt, else `Whole`, so an
/// only receipt placed in the directory by hand never counts as a whole run), then each of the store's own
/// receipts not already among them, and a line for each directory file that is not a receipt. `fingerprint` is the directory's, taken before it was read.
pub(super) fn rebuild_index(repo_root: &Path, base: &Path, fingerprint: String) -> StoreIndex {
    let listing = read_directory(repo_root);
    let shared: BTreeSet<(String, String)> =
        listing.receipts.iter().map(|receipt| (receipt.check.id.clone(), receipt.id.clone())).collect();
    let mut receipts: Vec<StoredReceipt> = listing
        .receipts
        .into_iter()
        .map(|receipt| StoredReceipt { scope: shared_scope(&receipt), receipt, in_directory: true })
        .collect();
    receipts.extend(
        store_receipts(base)
            .into_iter()
            .filter(|stored| !shared.contains(&(stored.receipt.check.id.clone(), stored.receipt.id.clone()))),
    );
    let refused = listing.refused.iter().map(|error| refused_line(repo_root, error)).collect();
    StoreIndex { fingerprint, receipts, refused }
}
