use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::directory::{is_json_file, read_receipt_head, sorted_entries};
use crate::receipt::{ReceiptFileError, RunScope, StoredReceipt};

use super::layout::{RECEIPTS, SCOPE_EXTENSION};
use super::RefusedCopy;

pub(super) fn store_receipts(base: &Path) -> (Vec<StoredReceipt>, Vec<RefusedCopy>, BTreeMap<String, Vec<String>>) {
    let mut receipts = Vec::new();
    let mut refused = Vec::new();
    let mut replaces = BTreeMap::new();
    let checks = sorted_entries(&base.join(RECEIPTS));
    for path in checks.iter().flat_map(|check| sorted_entries(check)).filter(|path| is_json_file(path)) {
        match read_receipt_head(&path) {
            Ok(head) => {
                if !head.replaces.is_empty() {
                    replaces.insert(head.without_files.id.clone(), head.replaces);
                }
                receipts.push(StoredReceipt {
                    receipt: head.without_files,
                    scope: scope_of(&path),
                    in_directory: false,
                });
            }
            Err(error) => refused.push(refused_copy(&path, error)),
        }
    }
    (receipts, refused, replaces)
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
