use crate::lookup::replaced_ids;
use crate::receipt::StoredReceipt;

use super::Store;

impl Store {
    /// Every receipt the store knows of for `check_id`, in the directory and in the store alone, each with
    /// `in_directory` set from the directory, less those a newer directory receipt of the same key and platform names
    /// in its `replaces` (`replaced_ids`, spec s7): they answer nothing, though they stay in the directory and
    /// `receipt` and `full_receipt` still read them by id. Each has `code.files` empty (the index holds none): the
    /// files of the receipt a check stands on are read with `receipt_files`.
    pub fn receipts(&self, check_id: &str) -> Vec<StoredReceipt> {
        let of_check: Vec<&StoredReceipt> =
            self.index.receipts.iter().filter(|stored| stored.receipt.check.id == check_id).collect();
        let replaced = replaced_ids(of_check.iter().map(|stored| {
            let replaces = self.index.replaces.get(&stored.receipt.id).map_or(&[][..], Vec::as_slice);
            (&stored.receipt, stored.in_directory, replaces)
        }));
        of_check.into_iter().filter(|stored| !replaced.contains(&stored.receipt.id)).cloned().collect()
    }
}
