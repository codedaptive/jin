use std::fs;
use std::path::Path;

use crate::directory::{is_json_file, sorted_entries};
use crate::receipt::{receipt_head_from_bytes, ReceiptFileError, RunScope, StoredReceipt};

use super::layout::{RECEIPTS, SCOPE_EXTENSION};
use super::RefusedCopy;

/// The store's own receipts, `<base>/receipts/<folder>/<id>.json` under any folder name (each check's is named by
/// `check_folder_name`; the check id is read from the receipt), each kept without its covered files, with the scope
/// in its `<id>.scope` file, marked as not in the directory; and a `RefusedCopy` for each `.json` file there that
/// does not read back as a receipt. Each file is checked as `read_receipt_file` checks it before `code.files` is
/// taken out, one file at a time, as `read_directory_heads` reads the directory, so the read holds the lean receipts
/// and one file. A receipt whose scope cannot be read counts as `Failed`, the scope that never answers, so a lost
/// scope never lets a partial run answer for a whole one.
pub(super) fn store_receipts(base: &Path) -> (Vec<StoredReceipt>, Vec<RefusedCopy>) {
    let mut receipts = Vec::new();
    let mut refused = Vec::new();
    let checks = sorted_entries(&base.join(RECEIPTS));
    for path in checks.iter().flat_map(|check| sorted_entries(check)).filter(|path| is_json_file(path)) {
        let head = fs::read(&path)
            .map_err(|error| ReceiptFileError::Io { path: path.clone(), error: error.to_string() })
            .and_then(|bytes| receipt_head_from_bytes(&path, &bytes));
        match head {
            Ok(head) => receipts.push(StoredReceipt {
                receipt: head.without_files,
                scope: scope_of(&path),
                in_directory: false,
            }),
            Err(error) => refused.push(refused_copy(&path, error)),
        }
    }
    (receipts, refused)
}

/// The run scope in the `<id>.scope` file beside `path`, or `Failed` when it cannot be read.
fn scope_of(path: &Path) -> RunScope {
    fs::read(path.with_extension(SCOPE_EXTENSION))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or(RunScope::Failed)
}

/// The refusal of the store copy at `path`, named by its parent folder's name and its file stem.
fn refused_copy(path: &Path, error: ReceiptFileError) -> RefusedCopy {
    let name = |part: Option<&std::ffi::OsStr>| part.map(|part| part.to_string_lossy().into_owned()).unwrap_or_default();
    RefusedCopy { check_folder: name(path.parent().and_then(Path::file_name)), id: name(path.file_stem()), error }
}
