use super::Memory;
use cjin_store::Receipt;

impl Memory {
    pub(super) fn newest_receipt(
        &self, call: &str, matches: impl Fn(&Receipt) -> bool,
    ) -> Result<Option<Receipt>, String> {
        self.access(call, true, |state| {
            Ok(state.standing_receipts().rev().find(|(_, r)| matches(r)).map(|(_, r)| r.clone()))
        })
    }
}
