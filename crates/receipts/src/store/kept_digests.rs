use std::collections::BTreeMap;

use super::is_receipt_id;
use super::layout::DIGESTS;
use super::Store;

impl Store {
    pub(super) fn kept_digests(&self, id: &str) -> Option<BTreeMap<String, String>> {
        if !is_receipt_id(id) {
            return None;
        }
        let bytes = std::fs::read(self.base.join(DIGESTS).join(format!("{id}.json"))).ok()?;
        serde_json::from_slice(&bytes).ok()
    }
}
