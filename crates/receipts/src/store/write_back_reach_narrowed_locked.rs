use std::io;
use std::time::Duration;

use crate::key::ReceiptKey;
use crate::lookup::{narrowing_admits, Narrowing};
use crate::receipt::{key_of, RunScope, StoredReceipt, Verdict};

use super::Store;

impl Store {
    /// `write_back_reach_locked` for a reach receipt `narrowing`'s build and signature rules admit
    /// (`narrowing_admits`, which under `require_signature` or a `build` also asks a valid signature of the base
    /// receipt it carries): the stored reach receipt `id` of `base` and `key` is written into `validation/tensile/` as
    /// `write_back_reach_locked` writes it, and the answer is whether it is in the directory afterwards. A receipt the
    /// narrowing refuses, or an unknown id, answers false without the lock, even when it is already in the directory.
    /// A later receipt of the same key on the platform in the directory stands over `id` whatever its build or
    /// signature (spec s7, the newest attempt stands): when `id` is not itself in the directory, nothing is written and
    /// the answer is false. The narrowing filters only the receipt to write. Once it writes, it replaces the check's
    /// other receipts for the platform as `write_back_reach_locked` does, those the narrowing refuses included. With no
    /// `build` and `require_signature` off it answers as `write_back_reach_locked`. The caller passes its wait-report
    /// `interval` and `on_wait` callback, as for `acquire_lock`.
    pub fn write_back_reach_narrowed_locked(
        &mut self,
        id: &str,
        base: &str,
        key: &ReceiptKey,
        narrowing: &Narrowing,
        interval: Duration,
        on_wait: &mut dyn FnMut(Duration),
    ) -> io::Result<bool> {
        let answers = |stored: &StoredReceipt| {
            stored.scope == RunScope::Reach
                && stored.receipt.outcome.verdict != Verdict::NotAvailable
                && key_of(&stored.receipt) == *key
                && stored.receipt.reach.as_ref().is_some_and(|reach| reach.base == base)
                && narrowing_admits(&stored.receipt, narrowing)
        };
        if !self.receipt(id).is_some_and(|stored| answers(&stored)) {
            return Ok(false);
        }
        self.write_back_when(id, interval, on_wait, &answers)
    }
}
