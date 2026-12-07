use serde::{Deserialize, Serialize};

use super::{Receipt, RunScope};

/// A receipt the store knows of: the kind of run that made it and whether it is in the shared directory.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoredReceipt {
    /// From the store's index, `code.files` is empty: it never goes to `changed_since` or `changed_since_digests`
    /// (every covered file would read as added) nor to a write. Its files come from
    /// `receipt_files(&store.receipt_folder(stored), &receipt.id)`.
    pub receipt: Receipt,
    pub scope: RunScope,
    pub in_directory: bool,
}
