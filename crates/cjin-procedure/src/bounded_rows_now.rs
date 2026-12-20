use crate::BoundedRows;
use std::time::Duration;

impl BoundedRows<'_> {
    pub(crate) fn now(&self) -> Duration {
        (self.clock)()
    }
}
