use serde::{Deserialize, Serialize};

use crate::receipt::StoredReceipt;

use super::RefusedCopy;

/// The index, kept as `.jin/index.json`: the version of its shape, every receipt the store knows of, each without its
/// covered files (`code.files` empty), the lines naming each directory file that is not a receipt, each store copy that
/// is not a receipt, and the `directory_fingerprint` of the directory it was built from. An index of another version,
/// or whose fingerprint no longer matches the directory, is built again.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct StoreIndex {
    pub(super) version: u32,
    pub(super) fingerprint: String,
    pub(super) receipts: Vec<StoredReceipt>,
    pub(super) refused: Vec<String>,
    pub(super) refused_copies: Vec<RefusedCopy>,
}

impl StoreIndex {
    /// The version `rebuild_index` writes and `load_index` uses. An index without a version member is of version 0.
    pub(super) const VERSION: u32 = 1;
}
