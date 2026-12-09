use std::fs;
use std::path::Path;

use crate::receipt::{receipt_head_from_bytes, ReceiptFileError, ReceiptHead};

/// The receipt file at `path` read without its covered files (`receipt_head_from_bytes`); `Io` when it cannot be
/// read.
pub(crate) fn read_receipt_head(path: &Path) -> Result<ReceiptHead, ReceiptFileError> {
    let bytes = fs::read(path).map_err(|error| ReceiptFileError::Io { path: path.to_path_buf(), error: error.to_string() })?;
    receipt_head_from_bytes(path, &bytes)
}
