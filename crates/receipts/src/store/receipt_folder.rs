use std::path::PathBuf;

use crate::directory::{check_dir, legacy_check_folder};
use crate::receipt::StoredReceipt;

use super::{store_check_dir, Store};

impl Store {
    /// The folder a stored receipt's file is in: its check's folder in the shared directory (`check_dir`) when it
    /// was indexed there, else its check's folder in the store (`store_check_dir`). When `<receipt id>.json` is not
    /// a file there but is in the check's `legacy_check_folder`, that folder instead. Proved through
    /// `full_receipt`'s tests.
    pub(super) fn receipt_folder(&self, stored: &StoredReceipt) -> PathBuf {
        let check_id = &stored.receipt.check.id;
        let expected =
            if stored.in_directory { check_dir(&self.root, check_id) } else { store_check_dir(&self.base, check_id) };
        let file = format!("{}.json", stored.receipt.id);
        if expected.join(&file).is_file() {
            return expected;
        }
        legacy_check_folder(&expected, check_id).filter(|legacy| legacy.join(&file).is_file()).unwrap_or(expected)
    }
}
