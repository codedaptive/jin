use std::fs;
use std::path::Path;

use super::{receipt_from_bytes, Receipt, ReceiptFileError};

/// Reads one receipt file. The file's name (without `.json`), its `id` field and the id its text without `id` and
/// `signature` hashes to must all agree, or the file is refused as `NameMismatch`; a file whose name does not match
/// its text is not a receipt (spec s7, item 16).
pub fn read_receipt_file(path: &Path) -> Result<Receipt, ReceiptFileError> {
    let bytes = fs::read(path)
        .map_err(|error| ReceiptFileError::Io { path: path.to_path_buf(), error: error.to_string() })?;
    receipt_from_bytes(path, &bytes)
}
