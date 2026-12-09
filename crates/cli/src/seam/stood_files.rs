//! stood_files: the covered files of the receipt a check stands on, taken from its full read when that read gives
//! the answer `receipts::receipt_files` would.
use receipts::{FullReceipt, ReceiptFileError};
use std::collections::BTreeMap;

/// The covered files and entry digests of receipt `id`, from `full`, the full read of its file: the receipt's own
/// `code.files` when the read succeeded on a receipt whose id is `id`; `plain()` (`receipts::receipt_files` of the
/// same file) when it succeeded on another id or failed as `BadShape`; any other error as it is.
/// Why that gives `plain()`'s answer: the full and plain reads share the file read, the name check and the JSON check
/// (`checked_receipt_value`), where `Io`, `NotJson` and `NameMismatch` come from, so those errors are the same for
/// both. `FullReceipt`'s text flattens `Receipt` with no `deny_unknown_fields`, so a full read that succeeds holds the
/// receipt the plain read gives. Only the shape step can fail one read and not the other, so on `BadShape` the plain
/// read gives its own answer; on another id it gives its `NameMismatch`.
pub(crate) fn stood_files(
    full: Result<FullReceipt, ReceiptFileError>,
    id: &str,
    plain: &dyn Fn() -> Result<BTreeMap<String, String>, ReceiptFileError>,
) -> Result<BTreeMap<String, String>, ReceiptFileError> {
    match full {
        Ok(full) if full.receipt.id == id => Ok(full.receipt.code.files),
        Ok(_) | Err(ReceiptFileError::BadShape { .. }) => plain(),
        Err(error) => Err(error),
    }
}
