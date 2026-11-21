use std::path::Path;

use crate::receipt::{receipt_from_bytes, Receipt, ReceiptFileError};

/// The receipts among a commit's files, given as repo-relative path and bytes, and the files refused. A receipt is
/// a file at exactly `validation/tensile/<check>/<name>.json` whose name does not start with `.`; other files (the
/// test lists `tests-<hash>.txt`, dotfiles, deeper or shallower paths) are skipped. Each error names the file by
/// its repo-relative path.
pub(crate) fn commit_receipts(files: &[(String, Vec<u8>)]) -> (Vec<Receipt>, Vec<ReceiptFileError>) {
    let mut receipts = Vec::new();
    let mut refused = Vec::new();
    for (path, bytes) in files.iter().filter(|(path, _)| is_receipt_path(path)) {
        match receipt_from_bytes(Path::new(path), bytes) {
            Ok(receipt) => receipts.push(receipt),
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
