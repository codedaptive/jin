use receipts::{Receipt, ReceiptFileError, StoredReceipt};

pub type ReceiptRead<'a> = dyn Fn(&StoredReceipt) -> Result<Receipt, ReceiptFileError> + 'a;
