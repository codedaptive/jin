use super::{Memory, State};

impl Memory {
    pub(super) fn access_unbounded<T>(
        &self, block: impl FnOnce(&mut State) -> Result<T, String>,
    ) -> Result<T, String> {
        let state = self.0.lock();
        if let Some(first) = self.2.held() {
            return Err(first.to_string());
        }
        block(&mut *state.map_err(|e| e.to_string())?)
    }
}
