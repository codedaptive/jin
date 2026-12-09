use std::path::Path;

use super::{checked_receipt_value, from_checked_value, Receipt, ReceiptFileError};

/// Reads one receipt from its file's bytes. `path` names the file in every error, and its stem is the name that
/// must agree with the `id` field and the id the text without `id` and `signature` hashes to, or the bytes are
/// refused as `NameMismatch`; a file whose name does not match its text is not a receipt (spec s7, the `id`
/// part; s20, item 16). Counts in `tests` that disagree with its `not_counted` are `BadShape`.
pub(crate) fn receipt_from_bytes(path: &Path, bytes: &[u8]) -> Result<Receipt, ReceiptFileError> {
    from_checked_value(path, checked_receipt_value(path, bytes)?)
}
