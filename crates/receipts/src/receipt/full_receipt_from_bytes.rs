use std::path::Path;

use super::{checked_receipt_value, FullReceipt, ReceiptFileError};

/// Reads one full receipt from its file's bytes, under the same name check as `receipt_from_bytes`. A receipt
/// written without numbers, reproduces, replaces, settles or skipped names reads back with them empty, and without
/// `not_counted` with it false; counts that disagree with `not_counted` are `BadShape`.
pub(super) fn full_receipt_from_bytes(path: &Path, bytes: &[u8]) -> Result<FullReceipt, ReceiptFileError> {
    serde_json::from_value(checked_receipt_value(path, bytes)?)
        .map_err(|error| ReceiptFileError::BadShape { path: path.to_path_buf(), detail: error.to_string() })
}
