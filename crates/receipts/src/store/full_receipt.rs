use crate::receipt::{read_full_receipt_file, FullReceipt};

use super::Store;

impl Store {
    /// The receipt with id `id` with the parts added after milestone 1, of any check, from the shared directory
    /// `validation/jin/` or the store. When the same id is in both, the directory's file is read. The id is
    /// found in the index loaded at `open_store` or the last refresh, as `receipt` finds it: call `refresh()` to
    /// see another process's receipts. Its file is then read again, because the index holds each receipt without
    /// the parts added after milestone 1 and without its covered files. An unknown or malformed id, or a file that
    /// no longer reads back, gives `None`.
    pub fn full_receipt(&self, id: &str) -> Option<FullReceipt> {
        let stored = self.receipt(id)?;
        let folder = self.receipt_folder(&stored);
        read_full_receipt_file(&folder.join(format!("{id}.json"))).ok()
    }
}
