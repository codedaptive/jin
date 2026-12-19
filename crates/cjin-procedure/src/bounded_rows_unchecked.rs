use crate::bounded_rows::BoundedRows;
use std::sync::PoisonError;

impl BoundedRows<'_> {
    pub(crate) fn unchecked(&self) -> usize {
        self.missed.lock().unwrap_or_else(PoisonError::into_inner).len()
    }
}
