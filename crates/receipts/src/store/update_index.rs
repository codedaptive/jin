use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::directory::{read_receipt_head, receipt_file_paths};
use crate::receipt::StoredReceipt;

use super::{
    all_kept, clock_now, same_entries, stamp_of, store_receipts, update_directory, DirectoryPart, FileStamp,
    RefusedCopy, StoreIndex,
};

/// The store's own receipts and the store copies that are not receipts.
type StorePart = (Vec<StoredReceipt>, Vec<RefusedCopy>);

/// The index for what is on disk now, each receipt kept without its covered files, built from `previous` where it
/// still holds, and whether it must be saved: true only when there is no `previous` or an entry changed, never for a
/// build time alone (spec s7). Every directory receipt file is stamped first; when `previous` keeps each of them as it
/// is (`all_kept`: the same files, each stamp unchanged and not racy against `previous.built_at_ns`) and `wrote` is
/// not set, `previous` is the answer, unchanged, with nothing read or written.
///
/// Otherwise the directory part is brought up to date with no clock taken (`update_directory`: each file read again
/// whose stamp changed or is racy), and the store's copies are read again when it changed or `wrote` says the caller
/// has just written to the store or the directory (`store_receipts`), else `previous`'s are kept. When that candidate
/// holds the same entries as `previous` (`same_entries`), `previous` is the answer, its saved build time kept, and
/// nothing is written, not even the clock's probe. A racy file is so read again on each load rather than the index
/// saved: on unix it stays racy until something else changes and the index is saved, which costs rereads only.
///
/// Only an index that will be saved takes the file system's clock (`clock_now`) for its `built_at_ns`, and only then
/// is the directory part brought up to date again from `previous`, stamped and read after the clock, so every stamp in
/// the saved index is taken after its build time and a later edit, even in the same clock tick, is racy at the next
/// update. A kept directory file keeps the read of an earlier build, which was not racy against that build's time, so
/// any later edit changes its stamp. The store's copies are unstamped and may be read before the build time. The
/// candidate's reads came before the clock and are not reused, so a directory file that changed is read twice on an
/// update that saves; the store's copies, unstamped, are reused. With no `previous` the clock is taken first and
/// everything is read once.
///
/// Each directory receipt has the scope its own text gives (`shared_scope`: `Only` for an only receipt, `Reach` for a
/// reach receipt, else `Whole`, so an only receipt placed in the directory by hand never counts as a whole run); then
/// come each of the store's own receipts not already among them (by check id and id), and every store copy that is
/// not a receipt, whether or not the directory holds the same receipt. `replaces` holds each directory receipt that
/// names others in its `replaces`, by id; a store-only receipt's are not kept, since only a directory receipt replaces
/// another. The version is `StoreIndex::VERSION`.
pub(super) fn update_index(
    repo_root: &Path,
    base: &Path,
    previous: Option<StoreIndex>,
    wrote: bool,
) -> (StoreIndex, bool) {
    let Some(previous) = previous else {
        let built_at_ns = clock_now(base);
        let (directory, _) = update_directory(None, None, stamped(repo_root), &mut read_receipt_head);
        return (assemble(directory, store_receipts(base), built_at_ns), true);
    };
    if !wrote && all_kept(&previous, &stamped(repo_root)) {
        return (previous, false);
    }
    let (directory, kept_store) = split(previous.clone());
    let (candidate, changed) = brought_up_to_date(repo_root, &directory, previous.built_at_ns);
    let store = if changed || wrote { store_receipts(base) } else { kept_store };
    if same_entries(&assemble(candidate, store.clone(), previous.built_at_ns), &previous) {
        return (previous, false);
    }
    let built_at_ns = clock_now(base);
    let (directory, _) = brought_up_to_date(repo_root, &directory, previous.built_at_ns);
    (assemble(directory, store, built_at_ns), true)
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

/// `previous` brought up to date with the directory files as they are stamped now, and whether anything was read or
/// dropped.
fn brought_up_to_date(repo_root: &Path, previous: &DirectoryPart, built_at_ns: Option<i128>) -> (DirectoryPart, bool) {
    update_directory(Some(previous.clone()), built_at_ns, stamped(repo_root), &mut read_receipt_head)
}

/// The index of `directory` and the store's part, built at `built_at_ns`: the directory's receipts, then each of the
/// store's own not among them (by check id and id).
fn assemble(directory: DirectoryPart, (local, refused_copies): StorePart, built_at_ns: Option<i128>) -> StoreIndex {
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

/// `index` taken apart by value: its directory part (its files, its receipts in the directory and its `replaces`)
/// and its store part.
fn split(index: StoreIndex) -> (DirectoryPart, StorePart) {
    let (in_directory, local): (Vec<_>, Vec<_>) = index.receipts.into_iter().partition(|stored| stored.in_directory);
    let directory = DirectoryPart { files: index.files, receipts: in_directory, replaces: index.replaces };
    (directory, (local, index.refused_copies))
}
