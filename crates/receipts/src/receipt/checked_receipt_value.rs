use std::path::Path;

use serde_json::Value;

use super::{id_of_text, value_text_without_id, ReceiptFileError};

/// A receipt file's bytes as a JSON value, once its name is checked. `path` names the file in every error, and
/// its stem is the name that must agree with the `id` field and the id the text without `id` and `signature`
/// hashes to, or the bytes are refused as `NameMismatch`; a file whose name does not match its text is not a
/// receipt (spec s7, item 16).
pub(super) fn checked_receipt_value(path: &Path, bytes: &[u8]) -> Result<Value, ReceiptFileError> {
    let value: Value =
        serde_json::from_slice(bytes).map_err(|_| ReceiptFileError::NotJson { path: path.to_path_buf() })?;
    let name = path.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default();
    let text_id = id_of_text(&value_text_without_id(&value));
    if name != text_id || value.get("id").and_then(Value::as_str) != Some(text_id.as_str()) {
        return Err(ReceiptFileError::NameMismatch { path: path.to_path_buf(), name, text_id });
    }
    Ok(value)
}
