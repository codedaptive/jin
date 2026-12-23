use super::{Memory, State, Unusable};
use std::sync::{atomic::Ordering, LockResult, MutexGuard};
use std::time::{Duration, Instant};

fn lock(
    store: &Memory, since: Instant, read: bool, refusal: impl Fn() -> Option<Unusable>,
) -> Result<LockResult<MutexGuard<'_, State>>, String> {
    let limit = store.deadline().limit();
    loop {
        let state = store.0.lock();
        if let Some(first) = refusal() {
            return Err(first.to_string());
        }
        if read || !store.3.load(Ordering::Acquire) {
            return Ok(state);
        }
        let remaining = limit.saturating_sub(since.elapsed());
        if remaining.is_zero() {
            return Err(store.2.mark(Unusable::new(Unusable::PRUNE_RUNNING)).to_string());
        }
        drop(state);
        std::thread::sleep(Duration::from_millis(1).min(remaining));
    }
}

pub(super) fn execute<T>(
    store: &Memory, call: &str, read: bool, refusal: impl Fn() -> Option<Unusable>,
    block: impl FnOnce(&mut State) -> Result<T, String>,
) -> Result<T, String> {
    let since = Instant::now();
    let mut state = lock(store, since, read, refusal)?;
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
