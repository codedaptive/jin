use std::fs;
use std::path::Path;

use serde_json::Value;

use super::{id_of_text, value_text_without_id, Receipt, ReceiptFileError};

/// Reads one receipt file. The file's name (without `.json`), its `id` field and the id its text hashes to must
/// all agree, or the file is refused as `NameMismatch`; a file whose name does not match its text is not a
/// receipt (spec s7, item 16).
pub fn read_receipt_file(path: &Path) -> Result<Receipt, ReceiptFileError> {
    let bytes = fs::read(path)
        .map_err(|error| ReceiptFileError::Io { path: path.to_path_buf(), error: error.to_string() })?;
    let value: Value =
        serde_json::from_slice(&bytes).map_err(|_| ReceiptFileError::NotJson { path: path.to_path_buf() })?;
    let name = path.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default();
    let text_id = id_of_text(&value_text_without_id(&value));
    if name != text_id || value.get("id").and_then(Value::as_str) != Some(text_id.as_str()) {
        return Err(ReceiptFileError::NameMismatch { path: path.to_path_buf(), name, text_id });
    }
    serde_json::from_value(value)
        .map_err(|error| ReceiptFileError::BadShape { path: path.to_path_buf(), detail: error.to_string() })
}
