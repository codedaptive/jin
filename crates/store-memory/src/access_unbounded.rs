use super::{Memory, State};

impl Memory {
    pub(super) fn access_unbounded<T>(
        &self, block: impl FnOnce(&mut State) -> Result<T, String>,
    ) -> Result<T, String> {
        let state = self.0.lock();
        super::check_refusal::check_refusal(self.2.held())?;
        block(&mut *state.map_err(|e| e.to_string())?)
    }
}
