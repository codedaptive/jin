use std::process::Child;
use std::sync::{Mutex, MutexGuard, PoisonError};

static WATCHED: Mutex<Vec<Child>> = Mutex::new(Vec::new());

pub(crate) fn watched_syncs() -> MutexGuard<'static, Vec<Child>> {
    WATCHED.lock().unwrap_or_else(PoisonError::into_inner)
}
