use super::Memory;
use cjin_store::Receipt;

impl Memory {
    pub(super) fn receipt_by_id(&self, id: &str) -> Result<Option<Receipt>, String> {
        self.access("receipt", true, |state| {
            Ok(state.standing_receipts().find(|(key, _)| key == id).map(|(_, r)| r.clone()))
        })
    }
}
