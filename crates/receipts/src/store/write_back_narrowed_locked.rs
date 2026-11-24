use std::io;
use std::time::Duration;

use crate::lookup::{narrowing_admits, Narrowing};
use crate::receipt::{Receipt, RunScope, Verdict};

use super::Store;

impl Store {
    /// `write_back_locked` for a receipt `narrowing`'s build and signature rules admit (`narrowing_admits`): receipt
    /// `id` from the store is written into `validation/tensile/` as `write_back_locked` writes it, and the answer is
    /// whether it is in the directory afterwards. A receipt the narrowing refuses, or an unknown id, answers false
    /// without the lock, even when it is already in the directory, so the caller never answers from another build's
    /// receipt or an unsigned one. A later receipt of the same key on the platform in the directory stands over `id`
    /// whatever its build or signature (spec s7, the newest attempt stands): when `id` is not itself in the directory,
    /// nothing is written and the answer is false. The narrowing filters only the receipt to write. Once it writes,
    /// it replaces the check's other receipts for the platform as `write_back_locked` does, those the narrowing refuses
    /// included. With no `build` and `require_signature` off it answers as `write_back_locked`. The caller passes its
    /// wait-report `interval` and `on_wait` callback, as for `acquire_lock`.
    pub fn write_back_narrowed_locked(
        &mut self,
        id: &str,
        narrowing: &Narrowing,
        interval: Duration,
        on_wait: &mut dyn FnMut(Duration),
    ) -> io::Result<bool> {
        if !self.receipt(id).is_some_and(|stored| narrowing_admits(&stored.receipt, narrowing)) {
            return Ok(false);
        }
        let admits = |receipt: &Receipt| narrowing_admits(receipt, narrowing);
        self.write_back_when(
            id,
            interval,
            on_wait,
            &|stored| {
                stored.scope == RunScope::Whole
                    && stored.receipt.outcome.verdict != Verdict::NotAvailable
                    && admits(&stored.receipt)
            },
        )
    }
}
