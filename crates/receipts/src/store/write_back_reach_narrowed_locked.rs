use std::io;
use std::time::Duration;

use crate::key::ReceiptKey;
use crate::lookup::{narrowing_admits, Narrowing};
use crate::receipt::{key_of, RunScope, StoredReceipt, Verdict};

use super::Store;

impl Store {
    /// `write_back_reach_locked` for a reach receipt `narrowing_admits` admits (validly build-signed, of `build` when
    /// set, made here under `here`, recorded under the outside state the narrowing's `outside` asks, and carrying a
    /// validly build-signed base receipt): the stored reach receipt `id` of `base` and `key` is written into
    /// `validation/jin/` as `write_back_reach_locked` writes it, and the answer is whether it is in the directory
    /// afterwards. A receipt with `only` names (kept in the store only, s13), one the narrowing refuses, one recorded
    /// under another outside state than the narrowing's `outside` asks included, or an unknown id answers false without
    /// the lock, even when it is already in the directory. A later receipt of the same key on the platform in the
    /// directory stands over `id` whatever its build, signature or outside state (spec s7: a write-back never takes the
    /// place of a newer attempt): when one stands and `id` is not itself in the directory, nothing is written and the
    /// answer is false. The narrowing filters only the receipt to write. Once it writes, it replaces the check's other
    /// receipts for the platform, of any code and whatever the narrowing says of them, as `write_back_reach_locked`
    /// does. The caller passes its wait-report `interval` and `on_wait` callback, as for `acquire_lock`.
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
                && stored.receipt.only.is_none()
                && narrowing_admits(&stored.receipt, narrowing)
        };
        if !self.receipt(id).is_some_and(|stored| answers(&stored)) {
            return Ok(false);
        }
        self.write_back_when(id, interval, on_wait, &answers)
    }
}
