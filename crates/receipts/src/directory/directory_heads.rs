use crate::receipt::{ReceiptFileError, ReceiptHead};

/// What the shared directory holds, read lean: each receipt file that reads back, kept without its covered files, and
/// why each other `*.json` file `is_json_file` keeps under a check's folder is not a receipt.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DirectoryHeads {
    pub heads: Vec<ReceiptHead>,
    pub refused: Vec<ReceiptFileError>,
}
