use serde::{Deserialize, Serialize};

use crate::receipt::StoredReceipt;

/// The index, kept as `.tensile/index.json`: every receipt the store knows of, the lines naming each directory
/// file that is not a receipt, and the `directory_fingerprint` of the directory it was built from. A fingerprint
/// that no longer matches the directory means the index is stale and is built again.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct StoreIndex {
    pub(super) fingerprint: String,
    pub(super) receipts: Vec<StoredReceipt>,
    pub(super) refused: Vec<String>,
}
