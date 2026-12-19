use crate::bounded_rows::BoundedRows;
use std::sync::atomic::Ordering::Relaxed;

impl BoundedRows<'_> {
    pub(crate) fn disarm(&self) {
        self.armed.store(false, Relaxed);
    }
}
