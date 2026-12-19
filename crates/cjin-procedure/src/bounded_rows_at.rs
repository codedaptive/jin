use crate::bounded_rows::BoundedRows;
use std::sync::PoisonError;

impl BoundedRows<'_> {
    pub(crate) fn at(&self, node: &str, level: &str) {
        *self.position.lock().unwrap_or_else(PoisonError::into_inner) = (node.into(), level.into());
    }
}
