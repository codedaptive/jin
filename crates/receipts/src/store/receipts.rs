use crate::receipt::StoredReceipt;

use super::Store;

impl Store {
    /// Every receipt the store knows of for `check_id`, in the directory and in the store alone, each with
    /// `in_directory` set from the directory.
    pub fn receipts(&self, check_id: &str) -> Vec<StoredReceipt> {
        self.index.receipts.iter().filter(|stored| stored.receipt.check.id == check_id).cloned().collect()
    }
}
