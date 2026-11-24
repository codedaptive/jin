use std::io;
use std::time::Duration;

use crate::receipt::{RunScope, Verdict};

use super::Store;

impl Store {
    /// Writes receipt `id` from the store into `validation/tensile/` when the directory lacks it (spec s7 write-back),
    /// replacing the same check's receipt for its platform as `publish` does, and returns whether the receipt is in
    /// the directory afterwards. Only a whole run's receipt is written: its scope is `Whole` and its verdict is not
    /// `not available`, `publish`'s rule for a whole run; any other not in the directory, a reach receipt included,
    /// answers false. Where a
    /// receipt of the same check, platform and key that started later is already in the directory, that one stands
    /// (spec s7): nothing is written and the answer is false, since `id` is not in the directory and the caller must
    /// not answer from it. A receipt of other code on the platform is still replaced. The first answer comes from the
    /// index as loaded (or last refreshed). The test names from its results (`test_names`) are read next, before the
    /// lock; they hash to the receipt's own list, so they are right under it too. When they cannot be read, or do not
    /// hash to it, nothing is written, the answer is false and the lock is not taken. Only when there is something to
    /// write does it take `.tensile/lock`, read the index again under it and decide again, since another run may have
    /// written the receipt, or a later one, first. The file is copied byte for byte from the store, with those names
    /// (`write_back_when`). The caller answers from the receipt when this returns true. The caller passes its
    /// wait-report `interval` and `on_wait` callback, as for `acquire_lock`.
    pub fn write_back_locked(
        &mut self,
        id: &str,
        interval: Duration,
        on_wait: &mut dyn FnMut(Duration),
    ) -> io::Result<bool> {
        self.write_back_when(
            id,
            interval,
            on_wait,
            &|stored| stored.scope == RunScope::Whole && stored.receipt.outcome.verdict != Verdict::NotAvailable,
            &|_| true,
        )
    }
}
