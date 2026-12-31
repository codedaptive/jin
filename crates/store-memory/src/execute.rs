use super::{Memory, State, Unusable};
use std::sync::{LockResult, MutexGuard};
use std::time::Instant;

fn lock(
    store: &Memory, since: Instant, read: bool, refusal: impl Fn() -> Option<Unusable>,
) -> Result<LockResult<MutexGuard<'_, State>>, String> {
    super::lock_paced::lock_paced(store, read, refusal, || since.elapsed(), std::thread::sleep)
}

pub(super) fn execute<T>(
    store: &Memory, call: &str, read: bool, refusal: impl Fn() -> Option<Unusable>,
    block: impl FnOnce(&mut State) -> Result<T, String>,
) -> Result<T, String> {
    let since = Instant::now();
    let mut state = lock(store, since, read, refusal)?;
    if read {
        store.deadline().check(call, since, Instant::now()).map_err(|e| store.2.mark_budget(e).to_string())?;
    }
    let result = state.as_mut().map_err(|e| e.to_string()).and_then(|state| block(state));
    if read {
        store.deadline().spend(since, Instant::now());
    }
    let result = result.map_err(|error| {
        if call == "save_receipt" && error.starts_with(cjin_store::REFUSED_RECEIPT) {
            return error;
        }
        store.2.mark(Unusable::new(format!("{call}: {error}"))).to_string()
    });
    if let (false, Err(overrun)) = (read, store.deadline().check_save(call, since, Instant::now())) {
        store.2.mark(overrun);
    }
    result
}
