use crate::bounded_rows::BoundedRows;
use std::collections::HashSet;
use std::sync::PoisonError;

impl BoundedRows<'_> {
    pub(crate) fn checked(&self) -> usize {
        let memo = self.memo.lock().unwrap_or_else(PoisonError::into_inner);
        let missed = self.missed.lock().unwrap_or_else(PoisonError::into_inner);
        memo.keys().map(|(path, _)| path).filter(|path| !missed.contains(*path)).collect::<HashSet<_>>().len()
    }
}
