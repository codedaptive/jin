use crate::BoundedRows;
use std::sync::PoisonError;
use std::time::Duration;

impl BoundedRows<'_> {
    pub(crate) fn fired_at(&self) -> Option<Duration> {
        self.fired.lock().unwrap_or_else(PoisonError::into_inner)
            .as_ref().map(|(_, _, _, met)| *met)
    }
}
