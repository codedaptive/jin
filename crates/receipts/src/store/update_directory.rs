use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::receipt::{shared_scope, ReceiptFileError, ReceiptHead, StoredReceipt};

use super::{is_racy, DirectoryPart, FileStamp, IndexedFile};

/// A previous file's entry as it is carried over: the file, its receipt when it read as one, and its `replaces` by
/// id when it names others.
struct Kept {
    file: IndexedFile,
    receipt: Option<StoredReceipt>,
    replaces: Option<(String, Vec<String>)>,
}

/// The directory's part of the index for `listing` (every directory receipt file now, in path order, with its
/// stamp), carrying over from `previous` each file whose stamp is the one kept and not racy, and calling `read` once
/// for each other file. A file that is not a receipt stays named, with its error, until its stamp changes. The
/// result is what `update_directory(None, ..)` gives for the same listing and contents (spec s7: delete the store and
/// no answer changes); the flag is false only when nothing was read or dropped, and then the result is `previous`.
/// `built_at_ns` is the previous part's build time, the file system's clock taken before the stamps and reads it
/// holds: a stamp at or after it may hide an edit made in the same tick (`is_racy`), so its file is read again.
pub(super) fn update_directory(
    previous: Option<DirectoryPart>,
    built_at_ns: Option<i128>,
    listing: Vec<(PathBuf, Option<FileStamp>)>,
    read: &mut dyn FnMut(&Path) -> Result<ReceiptHead, ReceiptFileError>,
) -> (DirectoryPart, bool) {
    let carried = previous.and_then(kept_by_path);
    let absent = carried.is_none();
    let (mut kept, previous_count) = carried.unwrap_or_default();
    let mut part = DirectoryPart::default();
    let mut reused = 0;
    let mut read_any = false;
    for (path, stamp) in listing {
        let trusted = stamp.filter(|stamp| !is_racy(stamp, built_at_ns));
        match (kept.remove(&path), trusted) {
            (Some(entry), Some(trusted)) if entry.file.stamp == Some(trusted) => {
                reused += 1;
                push_kept(&mut part, entry);
            }
            _ => {
                read_any = true;
                push_read(&mut part, path, stamp, read);
            }
        }
    }
    let changed = absent || read_any || reused != previous_count;
    (part, changed)
}

/// The previous part's entries by path, with how many files it held; `None` when its `Ok` files and its receipts
/// are not one to one, since then no file can be paired with its receipt.
fn kept_by_path(previous: DirectoryPart) -> Option<(BTreeMap<PathBuf, Kept>, usize)> {
    let oks = previous.files.iter().filter(|file| file.outcome.is_ok()).count();
    if oks != previous.receipts.len() {
        return None;
    }
    let count = previous.files.len();
    let replaces = previous.replaces;
    let mut receipts = previous.receipts.into_iter();
    let kept = previous
        .files
        .into_iter()
        .map(|file| {
            let receipt = if file.outcome.is_ok() { receipts.next() } else { None };
            let named = file.outcome.as_ref().ok().and_then(|id| Some((id.clone(), replaces.get(id)?.clone())));
            (file.path.clone(), Kept { file, receipt, replaces: named })
        })
        .collect();
    Some((kept, count))
}

fn push_kept(part: &mut DirectoryPart, entry: Kept) {
    part.files.push(entry.file);
    part.receipts.extend(entry.receipt);
    if let Some((id, replaces)) = entry.replaces {
        part.replaces.insert(id, replaces);
    }
}

/// Reads `path` and adds what it reads as. A later file with the same receipt id that names others overwrites the
/// earlier one's `replaces`, as a fresh build does.
fn push_read(
    part: &mut DirectoryPart,
    path: PathBuf,
    stamp: Option<FileStamp>,
    read: &mut dyn FnMut(&Path) -> Result<ReceiptHead, ReceiptFileError>,
) {
    let outcome = read(&path).map(|head| {
        let id = head.without_files.id.clone();
        if !head.replaces.is_empty() {
            part.replaces.insert(id.clone(), head.replaces);
        }
        part.receipts.push(StoredReceipt {
            scope: shared_scope(&head.without_files),
            receipt: head.without_files,
            in_directory: true,
        });
        id
    });
    part.files.push(IndexedFile { path, stamp, outcome });
}
