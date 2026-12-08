use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::directory::{read_receipt_head, receipt_file_paths};
use crate::receipt::StoredReceipt;

use super::{
    all_kept, clock_now, stamp_of, store_receipts, update_directory, DirectoryPart, FileStamp, RefusedCopy, StoreIndex,
};

/// The store's own receipts and the store copies that are not receipts.
type StorePart = (Vec<StoredReceipt>, Vec<RefusedCopy>);

/// The index for what is on disk now, each receipt kept without its covered files, built from `previous` where it
/// still holds. Every directory receipt file is stamped first; when `previous` keeps each of them as it is (`all_kept`:
/// the same files, each stamp unchanged and not racy against `previous.built_at_ns`) and `wrote` is not set,
/// `previous` is the answer, unchanged, with nothing read or written. Otherwise the file system's clock is taken
/// (`clock_now`) and becomes the new index's `built_at_ns`, and only then is every directory file stamped again and
/// read again where its stamp changed or is racy (`update_directory`), so every stamp and read this rebuild takes
/// comes after its `built_at_ns` (a kept file keeps the stamp and read of an earlier build, which came before that
/// build's time and so was not racy), and a later edit, even in the same clock tick, is racy at the next update. Each receipt
/// there has the scope its own text gives (`shared_scope`: `Only` for an only receipt, `Reach` for a reach receipt,
/// else `Whole`, so an only receipt placed in the directory by hand never counts as a whole run); then each of the
/// store's own receipts not already among them (by check id and id), and every store copy that is not a receipt,
/// whether or not the directory holds the same receipt (`store_receipts`). The store's copies are read again when
/// there is no `previous`, when the directory part changed, or when `wrote` says the caller has just written to the
/// store or the directory; otherwise `previous`'s are kept as they are. `replaces` holds each directory receipt that
/// names others in its `replaces`, by id; a store-only receipt's are not kept, since only a directory receipt
/// replaces another (`replaced_ids`). The version is `StoreIndex::VERSION`. The flag says the index must be saved: it
/// is false only when `previous` is the answer as it is: a rebuilt index is saved even when only its build time is new.
pub(super) fn update_index(
    repo_root: &Path,
    base: &Path,
    previous: Option<StoreIndex>,
    wrote: bool,
) -> (StoreIndex, bool) {
    match previous {
        Some(previous) if !wrote && all_kept(&previous, &stamped(repo_root)) => (previous, false),
        previous => (rebuild(repo_root, base, previous, wrote), true),
    }
}

/// Every directory receipt file, in path order, with its stamp.
fn stamped(repo_root: &Path) -> Vec<(PathBuf, Option<FileStamp>)> {
    receipt_file_paths(repo_root)
        .into_iter()
        .map(|path| {
            let stamp = stamp_of(&path);
            (path, stamp)
        })
        .collect()
}

/// The new index, its build time taken before the directory files are stamped and read.
fn rebuild(repo_root: &Path, base: &Path, previous: Option<StoreIndex>, wrote: bool) -> StoreIndex {
    let built_at_ns = clock_now(base);
    let (previous_directory, previous_store, previous_built_at) = match previous {
        Some(index) => split(index),
        None => (None, None, None),
    };
    let (directory, changed) =
        update_directory(previous_directory, previous_built_at, stamped(repo_root), &mut read_receipt_head);
    let (local, refused_copies) = match previous_store {
        Some(store) if !changed && !wrote => store,
        _ => store_receipts(base),
    };
    let shared: BTreeSet<(String, String)> = directory
        .receipts
        .iter()
        .map(|stored| (stored.receipt.check.id.clone(), stored.receipt.id.clone()))
        .collect();
    let mut receipts = directory.receipts;
    receipts.extend(
        local
            .into_iter()
            .filter(|stored| !shared.contains(&(stored.receipt.check.id.clone(), stored.receipt.id.clone()))),
    );
    StoreIndex {
        version: StoreIndex::VERSION,
        files: directory.files,
        receipts,
        refused_copies,
        replaces: directory.replaces,
        built_at_ns,
    }
}

/// `index` taken apart by value: its directory part (its files, its receipts in the directory and its `replaces`),
/// its store part and its build time.
fn split(index: StoreIndex) -> (Option<DirectoryPart>, Option<StorePart>, Option<i128>) {
    let (in_directory, local): (Vec<_>, Vec<_>) = index.receipts.into_iter().partition(|stored| stored.in_directory);
    let directory = DirectoryPart { files: index.files, receipts: in_directory, replaces: index.replaces };
    (Some(directory), Some((local, index.refused_copies)), index.built_at_ns)
}
