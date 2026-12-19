use crate::watched::Watched;
use std::sync::{Mutex, MutexGuard, PoisonError};

static WATCHED: Mutex<Watched> = Mutex::new(Watched { children: Vec::new(), ended_on_stop: 0 });

pub(crate) fn watched_syncs() -> MutexGuard<'static, Watched> {
    WATCHED.lock().unwrap_or_else(PoisonError::into_inner)
}
