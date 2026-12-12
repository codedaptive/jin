use super::stood_files::stood_files;
use receipts::{FullReceipt, Receipt, ReceiptFileError, Store, StoredReceipt};
use std::path::Path;

pub(super) fn receipt_from_file(
    store: &Store,
    stood: &StoredReceipt,
    full: &dyn Fn(&Path) -> Result<FullReceipt, ReceiptFileError>,
) -> Result<Receipt, ReceiptFileError> {
    let id = &stood.receipt.id;
    let path = store.receipt_folder(stood).join(format!("{id}.json"));
    stood_files(full(&path), id, &|| receipts::read_receipt_file(&path))
}
