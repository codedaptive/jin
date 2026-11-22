use std::collections::BTreeMap;
use std::path::Path;

use crate::receipt::{receipt_from_bytes, ReceiptFileError};

use super::CommitReceipt;

/// The receipts among a commit's files, given as repo-relative path and bytes, and the files refused. A receipt is
/// a file at exactly `validation/tensile/<check>/<name>.json` whose name does not start with `.`; each is paired
/// with the bytes of `<path>.minisig` when the files hold one. Other files (the signatures themselves, the test lists
/// `tests-<hash>.txt`, dotfiles, deeper or shallower paths) are skipped. Each error names the file by its
/// repo-relative path.
pub(crate) fn commit_receipts(files: &[(String, Vec<u8>)]) -> (Vec<CommitReceipt>, Vec<ReceiptFileError>) {
    let signatures: BTreeMap<&str, &Vec<u8>> =
        files.iter().filter_map(|(path, bytes)| Some((path.strip_suffix(".minisig")?, bytes))).collect();
    let mut receipts = Vec::new();
    let mut refused = Vec::new();
    for (path, bytes) in files.iter().filter(|(path, _)| is_receipt_path(path)) {
        match receipt_from_bytes(Path::new(path), bytes) {
            Ok(receipt) => receipts.push(CommitReceipt {
                receipt,
                bytes: bytes.clone(),
                signature: signatures.get(path.as_str()).map(|signature| signature.to_vec()),
            }),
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
