use crate::bounded_rows::BoundedRows;
use cjin_report::CheckDeadline;
use std::sync::PoisonError;

impl BoundedRows<'_> {
    pub(crate) fn deadline(&self) -> Option<CheckDeadline> {
        let (node, level, seconds_in) = self.fired.lock().unwrap_or_else(PoisonError::into_inner).clone()?;
        let rows_checked = self.checked();
        Some(CheckDeadline {
            rows_to_check: rows_checked + self.unchecked(),
            rows_checked,
            node,
            level,
            seconds_in,
        })
    }
}
