use std::io;
use std::time::Duration;

use crate::key::ReceiptKey;
use crate::lookup::{narrowing_admits, Narrowing};
use crate::receipt::{key_of, RunScope, Verdict};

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
        self.write_back_narrowed(id, None, narrowing, parallel, interval, on_wait)
    }

    pub(super) fn write_back_narrowed(
        &mut self,
        id: &str,
        key: Option<&ReceiptKey>,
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
                    && key.is_none_or(|key| key_of(&stored.receipt) == *key)
                    && narrowing_admits(&stored.receipt, narrowing)
            },
            &|_| true,
        )
    }
}
