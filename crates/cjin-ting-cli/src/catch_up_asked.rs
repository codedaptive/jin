use crate::{idle_clock::IdleClock, CliTing};
use std::sync::PoisonError;
use std::time::Instant;

impl CliTing {
    pub(crate) fn catch_up_asked(&self, at: Instant) {
        *self.idle.lock().unwrap_or_else(PoisonError::into_inner) = IdleClock { asked: Some(at), work_seen: false };
    }
}
