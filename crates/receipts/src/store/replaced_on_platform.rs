use crate::key::ReceiptKey;
use crate::lookup::started_order;
use crate::receipt::{key_of, StoredReceipt};

use super::Store;

impl Store {
    /// The ids of `check_id`'s directory receipts under `key` on `platform`, oldest first (`started_order`): the
    /// receipts a new whole run of the check under that key stands in place of, which it names in its `replaces`
    /// (spec s7, "One receipt standing for each check and platform"). It reads the index whole, so a receipt an
    /// earlier run already replaced is listed too and the new run names every same-key predecessor. The caller (the
    /// run, filling a new receipt's `replaces`) must call it holding the check's lock (`check_lock_path`) after
    /// `refresh`, so no receipt shared since is missed.
    pub fn replaced_on_platform(&self, check_id: &str, key: &ReceiptKey, platform: &str) -> Vec<String> {
        let mut same: Vec<&StoredReceipt> = self
            .index
            .receipts
            .iter()
            .filter(|stored| {
                stored.in_directory
                    && stored.receipt.check.id == check_id
                    && stored.receipt.platform == platform
                    && key_of(&stored.receipt) == *key
            })
            .collect();
        same.sort_by(|a, b| started_order(a, b));
        same.into_iter().map(|stored| stored.receipt.id.clone()).collect()
    }
}
