use crate::receipt::{Receipt, ReceiptFileError};

/// What the shared directory holds: the receipt files that read back, and why each other `*.json` file under a
/// check's folder is not a receipt.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DirectoryListing {
    pub receipts: Vec<Receipt>,
    pub refused: Vec<ReceiptFileError>,
}
