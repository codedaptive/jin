use super::{access, Memory, State};

impl Memory {
    pub(super) fn access_after_stop(
        &self, call: &str, block: impl FnOnce(&mut State) -> Result<(), String>,
    ) -> Result<(), String> {
        access::execute(self, call, false, || self.2.held().filter(|_| !self.2.budget_only()), block)
    }
}
