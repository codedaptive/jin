use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::directory::{read_receipt_head, receipt_file_paths};
use crate::receipt::StoredReceipt;

use super::{
    all_kept, clock_now, same_entries, stamp_of, store_receipts, update_directory, DirectoryPart, FileStamp,
    RefusedCopy, StoreIndex,
};

type StorePart = (Vec<StoredReceipt>, Vec<RefusedCopy>, BTreeMap<String, Vec<String>>);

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

fn assemble(
    directory: DirectoryPart,
    (local, refused_copies, local_replaces): StorePart,
    built_at_ns: Option<i128>,
) -> StoreIndex {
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
    let mut replaces = directory.replaces;
    for (id, named) in local_replaces {
        replaces.entry(id).or_insert(named);
    }
    StoreIndex {
        version: StoreIndex::VERSION,
        files: directory.files,
        receipts,
        refused_copies,
        replaces,
        built_at_ns,
    }
}

fn split(index: StoreIndex) -> (DirectoryPart, StorePart) {
    let (in_directory, local): (Vec<_>, Vec<_>) = index.receipts.into_iter().partition(|stored| stored.in_directory);
    let local_ids: BTreeSet<&str> = local.iter().map(|stored| stored.receipt.id.as_str()).collect();
    let (local_replaces, replaces): (BTreeMap<_, _>, BTreeMap<_, _>) =
        index.replaces.into_iter().partition(|(id, _)| local_ids.contains(id.as_str()));
    let directory = DirectoryPart { files: index.files, receipts: in_directory, replaces };
    (directory, (local, index.refused_copies, local_replaces))
}
