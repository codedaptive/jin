use super::StoreCall;
use std::time::Instant;

impl StoreCall {
    pub(crate) fn refused_at(&self) -> Option<Instant> {
        *self.refused_at.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[cfg(test)]
#[path = "refused_at_tests.rs"]
mod tests;
