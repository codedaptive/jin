use std::fs;
use std::path::Path;

use super::{full_receipt_from_bytes, FullReceipt, ReceiptFileError};

/// Reads one receipt file with the parts added after milestone 1, under the same name check as
/// `read_receipt_file`: the file's name (without `.json`), its `id` field and the id its text hashes to must all
/// agree, or the file is refused as `NameMismatch`.
pub fn read_full_receipt_file(path: &Path) -> Result<FullReceipt, ReceiptFileError> {
    let bytes = fs::read(path)
        .map_err(|error| ReceiptFileError::Io { path: path.to_path_buf(), error: error.to_string() })?;
    full_receipt_from_bytes(path, &bytes)
}
