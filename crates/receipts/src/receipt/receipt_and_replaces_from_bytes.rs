use std::path::Path;

use super::{checked_receipt_value, from_checked_value, replaces_of, Receipt, ReceiptFileError};

/// One receipt and the ids its text names in `replaces` (`replaces_of`), from one parse of its file's bytes, refused
/// exactly as `receipt_from_bytes` refuses it.
pub(crate) fn receipt_and_replaces_from_bytes(
    path: &Path,
    bytes: &[u8],
) -> Result<(Receipt, Vec<String>), ReceiptFileError> {
    let value = checked_receipt_value(path, bytes)?;
    let replaces = replaces_of(&value);
    Ok((from_checked_value(path, value)?, replaces))
}
