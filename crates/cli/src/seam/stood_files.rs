use receipts::{FullReceipt, Receipt, ReceiptFileError};

pub(crate) fn stood_files(
    full: Result<FullReceipt, ReceiptFileError>,
    id: &str,
    plain: &dyn Fn() -> Result<Receipt, ReceiptFileError>,
) -> Result<Receipt, ReceiptFileError> {
    match full {
        Ok(full) if full.receipt.id == id => Ok(full.receipt),
        Ok(_) | Err(ReceiptFileError::BadShape { .. }) => plain(),
        Err(error) => Err(error),
    }
}
