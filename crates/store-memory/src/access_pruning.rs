use super::{Memory, State, Unusable};
use std::sync::atomic::{AtomicBool, Ordering};

struct Pruning<'a>(&'a AtomicBool);

impl Drop for Pruning<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl Memory {
    pub(super) fn access_pruning<T>(
        &self, block: impl FnOnce(&mut State) -> Result<T, String>,
    ) -> Result<T, String> {
        let fault = |error| self.2.mark(Unusable::new(format!("prune_all: {error}"))).to_string();
        let state = self.0.lock().map_err(|e| fault(e.to_string()))?;
        if let Some(first) = self.2.held() {
            return Err(first.to_string());
        }
        if self.3.swap(true, Ordering::AcqRel) {
            return Err(self.2.mark(Unusable::new(Unusable::PRUNE_RUNNING)).to_string());
        }
        let pruning = Pruning(&self.3);
        let mut snapshot = state.clone();
        drop(state);

        let result = block(&mut snapshot);
        let mut state = self.0.lock().map_err(|e| fault(e.to_string()))?;
        if result.is_ok() {
            std::mem::swap(&mut *state, &mut snapshot);
        }
        let result = result.map_err(fault);
        drop(pruning);
        drop(state);
        result
    }
}
