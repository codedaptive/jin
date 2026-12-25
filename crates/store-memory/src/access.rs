use super::{execute::execute, Memory, State};

impl Memory {
    pub(super) fn access<T>(
        &self, call: &str, read: bool, block: impl FnOnce(&mut State) -> Result<T, String>,
    ) -> Result<T, String> {
        if read {
            return execute(self, call, true, || self.2.held(), block);
        }
        self.access_holding(call, |state, _| Ok((block(state)?, cjin_store::Held::default())))
    }
}
