use std::path::Path;

use crate::receipt::{receipt_from_bytes, ReceiptFileError};

use super::CommitReceipt;

/// The receipts among a commit's files, given as repo-relative path and bytes, and the files refused. A receipt is
/// a file at exactly `validation/tensile/<folder>/<name>.json` whose name does not start with `.`, under any
/// non-empty folder name (each check's is named by `check_folder_name`; the check id is read from the receipt),
/// kept with the bytes it was read from. Other files (the test lists `tests-<hash>.txt`, any other name that does
/// not end in `.json`, dotfiles, deeper or shallower paths) are skipped. Each error names the file by its
/// repo-relative path.
pub(crate) fn commit_receipts(files: &[(String, Vec<u8>)]) -> (Vec<CommitReceipt>, Vec<ReceiptFileError>) {
    let mut receipts = Vec::new();
    let mut refused = Vec::new();
    for (path, bytes) in files.iter().filter(|(path, _)| is_receipt_path(path)) {
        match receipt_from_bytes(Path::new(path), bytes) {
            Ok(receipt) => receipts.push(CommitReceipt { receipt, bytes: bytes.clone() }),
            Err(error) => refused.push(error),
        }
    }
    (receipts, refused)
}

fn is_receipt_path(path: &str) -> bool {
    match path.split('/').collect::<Vec<_>>().as_slice() {
        ["validation", "tensile", check, name] => {
            !check.is_empty() && !name.starts_with('.') && name.ends_with(".json")
        }
        _ => false,
    }
}
