use super::{FaultMet, FaultsMet};
use std::sync::PoisonError;

impl FaultsMet {
    pub(crate) fn take(&self) -> Vec<FaultMet> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}
