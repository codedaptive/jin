use crate::key::ReceiptKey;
use crate::lookup::started_order;
use crate::receipt::{key_of, StoredReceipt};

use super::{kept_as_shared, ReceiptsMode, Store};

impl Store {
    pub fn replaced_on_platform(&self, check_id: &str, key: &ReceiptKey, platform: &str) -> Vec<String> {
        let local = matches!(self.mode, ReceiptsMode::Local { .. });
        let mut same: Vec<&StoredReceipt> = self
            .index
            .receipts
            .iter()
            .filter(|stored| {
                (stored.in_directory || (local && kept_as_shared(stored)))
                    && stored.receipt.check.id == check_id
                    && stored.receipt.platform == platform
                    && key_of(&stored.receipt) == *key
            })
            .collect();
        same.sort_by(|a, b| started_order(a, b));
        same.into_iter().map(|stored| stored.receipt.id.clone()).collect()
    }
}
