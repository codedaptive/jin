use super::{Memory, State, Unusable};
use std::time::Instant;

impl Memory {
    pub(super) fn access<T>(
        &self, call: &str, read: bool, block: impl FnOnce(&mut State) -> Result<T, String>,
    ) -> Result<T, String> {
        execute(self, call, read, || self.2.held(), block)
    }
}

pub(super) fn execute<T>(
    store: &Memory, call: &str, read: bool, refusal: impl FnOnce() -> Option<Unusable>,
    block: impl FnOnce(&mut State) -> Result<T, String>,
) -> Result<T, String> {
    let since = Instant::now();
    let mut state = store.0.lock();
    if let Some(first) = refusal() {
        return Err(first.to_string());
    }
    if read {
        store.deadline().check(call, since).map_err(|e| store.2.mark_budget(e).to_string())?;
    }
    let result = state.as_mut().map_err(|e| e.to_string()).and_then(|state| block(state));
    if read {
        store.deadline().spend(since);
    }
    let result = result.map_err(|error| {
        if call == "save_receipt" && error.starts_with(cjin_store::REFUSED_RECEIPT) {
            return error;
        }
        store.2.mark(Unusable::new(format!("{call}: {error}"))).to_string()
    });
    if let (false, Err(overrun)) = (read, store.deadline().check_save(call, since)) {
        store.2.mark(overrun);
    }
    result
}
