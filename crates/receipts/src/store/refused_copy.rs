use serde::{Deserialize, Serialize};

use crate::receipt::ReceiptFileError;

/// A store copy, `.jin/receipts/<check_folder>/<id>.json`, that is not a receipt: the name of its check's folder, its
/// file stem and why it was refused. It never answers and it is reported, as `DirectoryHeads.refused` reports a
/// directory file (spec s7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefusedCopy {
    pub check_folder: String,
    pub id: String,
    pub error: ReceiptFileError,
}
