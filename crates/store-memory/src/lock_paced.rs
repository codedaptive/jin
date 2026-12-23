use super::{Memory, State, Unusable};
use std::sync::{atomic::Ordering, LockResult, MutexGuard};
use std::time::Duration;

pub(super) fn lock_paced(
    store: &Memory, read: bool, refusal: impl Fn() -> Option<Unusable>,
    elapsed: impl Fn() -> Duration, mut pause: impl FnMut(Duration),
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
        let remaining = limit.saturating_sub(elapsed());
        if remaining.is_zero() {
            return Err(store.2.mark(Unusable::new(Unusable::PRUNE_RUNNING)).to_string());
        }
        drop(state);
        pause(Duration::from_millis(1).min(remaining));
    }
}
