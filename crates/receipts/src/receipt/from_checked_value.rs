use std::path::Path;

use serde::de::DeserializeOwned;
use serde_json::Value;

use super::ReceiptFileError;

/// The typed receipt held in `value`, a receipt file's text that `checked_receipt_value` has already parsed and
/// name-checked; a value that does not have the type's shape is `BadShape`, naming `path`.
pub(crate) fn from_checked_value<T: DeserializeOwned>(path: &Path, value: Value) -> Result<T, ReceiptFileError> {
    serde_json::from_value(value)
        .map_err(|error| ReceiptFileError::BadShape { path: path.to_path_buf(), detail: error.to_string() })
}
