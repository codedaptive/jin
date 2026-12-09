use std::path::{Path, PathBuf};

use ccvcslib::{RevisionEntry, RevisionEntryKind};

use crate::entries::ReadBlobs;
use crate::receipt::{receipt_and_replaces_from_bytes, ReceiptFileError};

use super::CommitReceipt;

/// The most receipt blob ids asked of `read` at once: it caps how many receipts' bytes are held at one time, while
/// keeping the git calls few for a commit holding many receipts.
const RECEIPT_BATCH: usize = 64;

/// The receipts among `tree`, a commit's listing, and the files refused. A receipt is a file at exactly
/// `validation/jin/<folder>/<name>.json` whose name does not start with `.`, under any non-empty folder name (each
/// check's is named by `check_folder_name`; the check id is read from the receipt); a gitlink there is not one. Other
/// files (the test lists `tests-<hash>.txt`, any other name that does not end in `.json`, dotfiles, deeper or
/// shallower paths) are skipped. The receipt files are read in path order, at most `RECEIPT_BATCH` blob ids per
/// `read` call; each blob is parsed once and dropped, and a parsed receipt is kept with its blob id and the ids its
/// text names in `replaces`, both from that one parse (`receipt_and_replaces_from_bytes`). Each error names the file
/// by its repo-relative path. A batch `read` that fails is narrowed: its ids are read one at a time, a blob that
/// still cannot be read is refused as `ReceiptFileError::Io`, and the other files are still read. Every read error
/// counts as one blob's, whatever its cause: a git that cannot start has already failed the listing in
/// `commit_check_files`, which `read_commit` runs first.
pub(crate) fn commit_receipts(
    tree: &[RevisionEntry],
    read: &ReadBlobs<'_>,
) -> (Vec<CommitReceipt>, Vec<ReceiptFileError>) {
    let mut chosen: Vec<&RevisionEntry> = tree
        .iter()
        .filter(|entry| entry.kind() != RevisionEntryKind::NestedRepository && is_receipt_path(&entry.path))
        .collect();
    chosen.sort_by(|a, b| a.path.cmp(&b.path));
    let mut receipts = Vec::new();
    let mut refused = Vec::new();
    for batch in chosen.chunks(RECEIPT_BATCH) {
        let ids: Vec<String> = batch.iter().map(|entry| entry.id.clone()).collect();
        match read(&ids) {
            Ok(blobs) => parse_into(&mut receipts, &mut refused, batch, blobs),
            Err(_) => {
                for entry in batch {
                    match read(std::slice::from_ref(&entry.id)) {
                        Ok(blobs) => parse_into(&mut receipts, &mut refused, std::slice::from_ref(entry), blobs),
                        Err(error) => refused.push(ReceiptFileError::Io {
                            path: PathBuf::from(&entry.path),
                            error: error.to_string(),
                        }),
                    }
                }
            }
        }
    }
    (receipts, refused)
}

/// Parses each entry's blob, in order, keeping the receipt in `receipts` or the refusal in `refused`.
fn parse_into(
    receipts: &mut Vec<CommitReceipt>,
    refused: &mut Vec<ReceiptFileError>,
    entries: &[&RevisionEntry],
    blobs: Vec<Vec<u8>>,
) {
    for (entry, bytes) in entries.iter().zip(blobs) {
        match receipt_and_replaces_from_bytes(Path::new(&entry.path), &bytes) {
            Ok((receipt, replaces)) => receipts.push(CommitReceipt { receipt, id: entry.id.clone(), replaces }),
            Err(error) => refused.push(error),
        }
    }
}

fn is_receipt_path(path: &str) -> bool {
    match path.split('/').collect::<Vec<_>>().as_slice() {
        ["validation", "jin", check, name] => {
            !check.is_empty() && !name.starts_with('.') && name.ends_with(".json")
        }
        _ => false,
    }
}
