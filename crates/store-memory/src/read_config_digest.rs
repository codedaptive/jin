use super::Memory;

impl Memory {
    pub(super) fn read_config_digest(&self, id: &str) -> Result<Option<String>, String> {
        self.access("config_digest_of_receipt", true, |state| {
            Ok(state.standing_receipts().find(|(key, _)| key == id)
                .and_then(|_| state.receipt_configs.get(id).cloned()))
        })
    }
}
