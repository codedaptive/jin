use crate::directory::check_dir;
use crate::receipt::{read_full_receipt_file, FullReceipt};

use super::layout::RECEIPTS;
use super::Store;

impl Store {
    /// The receipt with id `id` with the parts added after milestone 1, of any check, from the shared directory
    /// `validation/tensile/` or the store. When the same id is in both, the directory's file is read. The id is
    /// found in the index loaded at `open_store` or the last refresh, as `receipt` finds it: call `refresh()` to
    /// see another process's receipts. Its file is then read again, because the index holds the milestone-1 view
    /// of each receipt. An unknown or malformed id, or a file that no longer reads back, gives `None`.
    pub fn full_receipt(&self, id: &str) -> Option<FullReceipt> {
        let stored = self.receipt(id)?;
        let folder = if stored.in_directory {
            check_dir(&self.root, &stored.receipt.check.id)
        } else {
            self.base.join(RECEIPTS).join(&stored.receipt.check.id)
        };
        read_full_receipt_file(&folder.join(format!("{id}.json"))).ok()
    }
}
