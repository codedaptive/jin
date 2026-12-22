use super::{execute::execute, Memory, State};

impl Memory {
    pub(super) fn access<T>(
        &self, call: &str, read: bool, block: impl FnOnce(&mut State) -> Result<T, String>,
    ) -> Result<T, String> {
        execute(self, call, read, || self.2.held(), block)
    }
}
