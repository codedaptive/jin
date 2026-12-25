use super::Memory;
use cjin_store::CallerEnv;

impl Memory {
    pub(super) fn read_caller_env(&self, id: &str) -> Result<Option<CallerEnv>, String> {
        self.access("caller_env_of_receipt", true, |state| {
            Ok(state.standing_receipts().any(|(key, _)| key == id)
                .then(|| state.receipt_envs.get(id).cloned().unwrap_or_default()))
        })
    }
}
