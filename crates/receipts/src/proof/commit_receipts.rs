use std::path::Path;

use ccvcslib::{RevisionEntry, RevisionEntryKind};

use crate::entries::{EntriesError, ReadBlobs};
use crate::receipt::{receipt_from_bytes, ReceiptFileError};

use super::CommitReceipt;

/// The most receipt blob ids asked of `read` at once: it caps how many receipts' bytes are held at one time, while
/// keeping the git calls few for a commit holding many receipts.
const RECEIPT_BATCH: usize = 64;

/// The receipts among `tree`, a commit's listing, and the files refused. A receipt is a file at exactly
/// `validation/jin/<folder>/<name>.json` whose name does not start with `.`, under any non-empty folder name (each
/// check's is named by `check_folder_name`; the check id is read from the receipt); a gitlink there is not one. Other
/// files (the test lists `tests-<hash>.txt`, any other name that does not end in `.json`, dotfiles, deeper or
/// shallower paths) are skipped. The receipt files are read in path order, at most `RECEIPT_BATCH` blob ids per
/// `read` call; each blob is parsed and dropped, and a parsed receipt is kept with its blob id. Each error names the
/// file by its repo-relative path; an error from `read` passes through.
pub(crate) fn commit_receipts(
    tree: &[RevisionEntry],
    read: &ReadBlobs<'_>,
) -> Result<(Vec<CommitReceipt>, Vec<ReceiptFileError>), EntriesError> {
    let mut chosen: Vec<&RevisionEntry> = tree
        .iter()
        .filter(|entry| entry.kind() != RevisionEntryKind::NestedRepository && is_receipt_path(&entry.path))
        .collect();
    chosen.sort_by(|a, b| a.path.cmp(&b.path));
    let mut receipts = Vec::new();
    let mut refused = Vec::new();
    for batch in chosen.chunks(RECEIPT_BATCH) {
        let ids: Vec<String> = batch.iter().map(|entry| entry.id.clone()).collect();
        for (entry, bytes) in batch.iter().zip(read(&ids)?) {
            match receipt_from_bytes(Path::new(&entry.path), &bytes) {
                Ok(receipt) => receipts.push(CommitReceipt { receipt, id: entry.id.clone() }),
                Err(error) => refused.push(error),
            }
        }
    }
    Ok((receipts, refused))
}

fn is_receipt_path(path: &str) -> bool {
    match path.split('/').collect::<Vec<_>>().as_slice() {
        ["validation", "jin", check, name] => {
            !check.is_empty() && !name.starts_with('.') && name.ends_with(".json")
        }
        _ => false,
    }
}
