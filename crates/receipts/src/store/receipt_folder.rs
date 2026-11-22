use std::path::PathBuf;

use crate::directory::check_dir;
use crate::receipt::StoredReceipt;

use super::layout::RECEIPTS;
use super::Store;

impl Store {
    /// The folder a stored receipt's file is in: its check's folder in the shared directory when it was indexed
    /// there, else `.tensile/receipts/<check>/`. Proved through `full_receipt`'s and `signature_status`'s tests.
    pub(super) fn receipt_folder(&self, stored: &StoredReceipt) -> PathBuf {
        if stored.in_directory {
            check_dir(&self.root, &stored.receipt.check.id)
        } else {
            self.base.join(RECEIPTS).join(&stored.receipt.check.id)
        }
    }
}
