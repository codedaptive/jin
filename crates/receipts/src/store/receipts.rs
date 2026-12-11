use crate::lookup::replaced_ids;
use crate::receipt::StoredReceipt;

use super::{kept_as_shared, ReceiptsMode, Store};

impl Store {
    pub fn receipts(&self, check_id: &str) -> Vec<StoredReceipt> {
        let local = matches!(self.mode, ReceiptsMode::Local { .. });
        let of_check: Vec<&StoredReceipt> =
            self.index.receipts.iter().filter(|stored| stored.receipt.check.id == check_id).collect();
        let replaced = replaced_ids(of_check.iter().map(|stored| {
            let replaces = self.index.replaces.get(&stored.receipt.id).map_or(&[][..], Vec::as_slice);
            (&stored.receipt, stored.in_directory || (local && kept_as_shared(stored)), replaces)
        }));
        of_check.into_iter().filter(|stored| !replaced.contains(&stored.receipt.id)).cloned().collect()
    }
}
