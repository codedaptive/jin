use std::io;
use std::time::Duration;

use crate::lookup::{narrowing_admits, Narrowing};
use crate::receipt::{RunScope, Verdict};

use super::Store;

impl Store {
    pub fn write_back_narrowed_locked_parallel(
        &mut self,
        id: &str,
        narrowing: &Narrowing,
        parallel: bool,
        interval: Duration,
        on_wait: &mut dyn FnMut(Duration),
    ) -> io::Result<bool> {
        if !self.receipt(id).is_some_and(|stored| narrowing_admits(&stored.receipt, narrowing)) {
            return Ok(false);
        }
        self.write_back_when(
            id,
            parallel,
            interval,
            on_wait,
            &|stored| {
                stored.scope == RunScope::Whole
                    && stored.receipt.outcome.verdict != Verdict::NotAvailable
                    && narrowing_admits(&stored.receipt, narrowing)
            },
            &|_| true,
        )
    }
}
