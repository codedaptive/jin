use crate::receipt::StoredReceipt;

use super::is_receipt_id;
use super::Store;

impl Store {
    /// The receipt with id `id`, of any check, from the shared directory `validation/jin/` or the store.
    /// When the same id is in both, the directory's entry comes back (`in_directory` true); the texts are the
    /// same, since a receipt is never changed and its id is the hash of its text. A file that does not read back
    /// as a receipt is not in the index, so it gives `None` (a directory one shows as a refused line instead).
    /// The answer comes from the index loaded at `open_store` or the last refresh: call `refresh()` to see
    /// another process's receipts. A malformed id (not 16 lowercase hex digits) gives `None`. The receipt has
    /// `code.files` empty (the index holds none): the files of the receipt a check stands on are read with
    /// `receipt_files`.
    pub fn receipt(&self, id: &str) -> Option<StoredReceipt> {
        if !is_receipt_id(id) {
            return None;
        }
        self.index.receipts.iter().find(|stored| stored.receipt.id == id).cloned()
    }
}
