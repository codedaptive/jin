use std::fs;
use std::path::Path;

use crate::directory::{is_json_file, sorted_entries};
use crate::receipt::{read_receipt_file, RunScope, StoredReceipt};

use super::layout::{RECEIPTS, SCOPE_EXTENSION};

/// The store's own receipts, `<base>/receipts/<folder>/<id>.json` under any folder name (each check's is named by
/// `check_folder_name`; the check id is read from the receipt), each with the scope in its `<id>.scope` file,
/// marked as not in the directory. A file that does not read back as a receipt is skipped. A receipt whose scope
/// cannot be read counts as `Failed`, the scope that never answers, so a lost scope never lets a partial run
/// answer for a whole one.
pub(super) fn store_receipts(base: &Path) -> Vec<StoredReceipt> {
    let checks = sorted_entries(&base.join(RECEIPTS));
    checks
        .iter()
        .flat_map(|check| sorted_entries(check))
        .filter(|path| is_json_file(path))
        .filter_map(|path| {
            let receipt = read_receipt_file(&path).ok()?;
            let scope = fs::read(path.with_extension(SCOPE_EXTENSION))
                .ok()
                .and_then(|bytes| serde_json::from_slice(&bytes).ok())
                .unwrap_or(RunScope::Failed);
            Some(StoredReceipt { receipt, scope, in_directory: false })
        })
        .collect()
}
