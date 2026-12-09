use std::path::Path;

use serde_json::error::Category;
use serde_json::Value;

use super::{id_of_text, value_text_without_id, value_with_unique_keys, ReceiptFileError};

/// A receipt file's bytes as a JSON value, once its name is checked. `path` names the file in every error. A text
/// that repeats a key in any object is refused as `BadShape`, naming the key, before the name is checked: it has no
/// single id (`value_with_unique_keys`). The file's stem is the name that must agree with the `id` field and the id
/// the text without `id` and `signature` hashes to, or the bytes are refused as `NameMismatch`; a file whose name
/// does not match its text is not a receipt (spec s7, the `id` row; s20, item 16). The readers take their typed
/// receipt from the value returned, and the head and commit readers take their `replaces` from it too, so each reads
/// its text in one parse.
pub(crate) fn checked_receipt_value(path: &Path, bytes: &[u8]) -> Result<Value, ReceiptFileError> {
    #[cfg(test)]
    super::RECEIPT_TEXT_PARSES.with(|parses| parses.set(parses.get() + 1));
    let value = value_with_unique_keys(bytes).map_err(|error| match error.classify() {
        Category::Data => ReceiptFileError::BadShape { path: path.to_path_buf(), detail: error.to_string() },
        _ => ReceiptFileError::NotJson { path: path.to_path_buf() },
    })?;
    let name = path.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default();
    let text_id = id_of_text(&value_text_without_id(&value));
    if name != text_id || value.get("id").and_then(Value::as_str) != Some(text_id.as_str()) {
        return Err(ReceiptFileError::NameMismatch { path: path.to_path_buf(), name, text_id });
    }
    Ok(value)
}
