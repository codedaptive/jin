use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::directory::read_directory_heads;
use crate::receipt::{shared_scope, StoredReceipt};

use super::{refused_line, store_receipts, StoreIndex};

/// Builds the index from what is on disk, each receipt kept without its covered files (`read_directory_heads`,
/// `store_receipts`): every receipt in the shared directory, in the directory, with the scope its own text gives
/// (`shared_scope`: `Only` for an only receipt, `Reach` for a reach receipt, else `Whole`, so an only receipt placed in
/// the directory by hand never counts as a whole run), then each of the store's own receipts not already among them,
/// a line for each directory file that is not a receipt, and every store copy that is not a receipt, whether or not
/// the directory holds the same receipt. `replaces` holds each directory receipt that names others in its `replaces`,
/// by id; a store-only receipt's are not kept, since only a directory receipt replaces another (`replaced_ids`). The
/// version is `StoreIndex::VERSION`; `fingerprint` is the directory's, taken before it was read.
pub(super) fn rebuild_index(repo_root: &Path, base: &Path, fingerprint: String) -> StoreIndex {
    let listing = read_directory_heads(repo_root);
    let shared: BTreeSet<(String, String)> = listing
        .heads
        .iter()
        .map(|head| (head.without_files.check.id.clone(), head.without_files.id.clone()))
        .collect();
    let mut replaces = BTreeMap::new();
    let mut receipts: Vec<StoredReceipt> = Vec::new();
    for head in listing.heads {
        if !head.replaces.is_empty() {
            replaces.insert(head.without_files.id.clone(), head.replaces);
        }
        receipts.push(StoredReceipt {
            scope: shared_scope(&head.without_files),
            receipt: head.without_files,
            in_directory: true,
        });
    }
    let (local, refused_copies) = store_receipts(base);
    receipts.extend(
        local
            .into_iter()
            .filter(|stored| !shared.contains(&(stored.receipt.check.id.clone(), stored.receipt.id.clone()))),
    );
    let refused = listing.refused.iter().map(|error| refused_line(repo_root, error)).collect();
    StoreIndex { version: StoreIndex::VERSION, fingerprint, receipts, refused, refused_copies, replaces }
}
