use std::io;
use std::time::Duration;

use crate::key::ReceiptKey;
use crate::receipt::{key_of, RunScope, StoredReceipt, Verdict};

use super::Store;

impl Store {
    /// Writes the stored reach receipt `id` back into `validation/jin/` when the directory lacks it (spec s7
    /// write-back, s13), and returns whether the receipt is in the directory afterwards. Only a reach run's receipt
    /// for this question counts: its scope is `Reach`, its verdict is not `not available`, its key is `key` and its
    /// reach member's base is `base`, the resolved commit id as `Reach::base` holds it, and it carries no `only` names
    /// (an `--only` receipt is kept in the store only, s13, whatever its scope file says). Any other id answers false,
    /// even one already in the directory, and the lock is never taken. A matching receipt already in the directory
    /// answers true. Otherwise it is `write_back_locked`'s write-back (`write_back_when`): a later receipt of the same
    /// key on the platform in the directory stands and the answer is false, and `.jin/lock`, then the check's lock,
    /// are taken only when there is something to write. The caller passes its wait-report `interval` and `on_wait`
    /// callback, as for `acquire_lock`.
    pub fn write_back_reach_locked(
        &mut self,
        id: &str,
        base: &str,
        key: &ReceiptKey,
        interval: Duration,
        on_wait: &mut dyn FnMut(Duration),
    ) -> io::Result<bool> {
        let answers = |stored: &StoredReceipt| {
            stored.scope == RunScope::Reach
                && stored.receipt.outcome.verdict != Verdict::NotAvailable
                && key_of(&stored.receipt) == *key
                && stored.receipt.reach.as_ref().is_some_and(|reach| reach.base == base)
                && stored.receipt.only.is_none()
        };
        if !self.receipt(id).is_some_and(|stored| answers(&stored)) {
            return Ok(false);
        }
        self.write_back_when(id, false, interval, on_wait, &answers)
    }
}
