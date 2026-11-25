use std::path::PathBuf;

use crate::directory::{check_folder_name, check_folder_names, directory_root};
use crate::receipt::StoredReceipt;

use super::layout::RECEIPTS;
use super::Store;

impl Store {
    /// The folder a stored receipt's file is in: its check's folder in the shared directory (`check_dir`) when it
    /// was indexed there, else its check's folder in the store, `.tensile/receipts/<check_folder_name>`. When
    /// `<receipt id>.json` is not a file there but is in the check's `legacy_check_folder`, that folder instead.
    pub fn receipt_folder(&self, stored: &StoredReceipt) -> PathBuf {
        let check_id = &stored.receipt.check.id;
        let parent = if stored.in_directory { directory_root(&self.root) } else { self.base.join(RECEIPTS) };
        let file = format!("{}.json", stored.receipt.id);
        check_folder_names(check_id)
            .into_iter()
            .map(|name| parent.join(name))
            .find(|folder| folder.join(&file).is_file())
            .unwrap_or_else(|| parent.join(check_folder_name(check_id)))
    }
}
