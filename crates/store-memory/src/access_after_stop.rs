use super::{execute::execute, Memory, State};

impl Memory {
    pub(super) fn access_after_stop(
        &self, call: &str, block: impl FnOnce(&mut State) -> Result<(), String>,
    ) -> Result<(), String> {
        execute(self, call, false, || self.2.held().filter(|_| !self.2.budget_only()), block)
    }
}
