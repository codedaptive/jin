use std::io;
use std::time::Duration;

use crate::lookup::{narrowing_admits, Narrowing};
use crate::receipt::{RunScope, Verdict};

use super::Store;

impl Store {
    /// Writes receipt `id` from the store into `validation/jin/` when the directory lacks it (spec s7 write-back), and
    /// answers whether it is in the directory afterwards. Only a whole run's receipt `narrowing_admits` admits is
    /// written: scope `Whole`, verdict not `not available`, validly build-signed, of `build` when set, made here under
    /// `here` (`mismatch_of` finds nothing) and recorded under the outside state and caller's values the narrowing's
    /// `outside` and `caller_env` ask. A receipt the narrowing refuses, or an unknown id, answers false without a lock,
    /// even when it is already in the directory, so the caller never answers from another build's receipt, an unsigned
    /// one, one not made here under `here`, or one made under other outside inputs or caller's values; any other kind
    /// not in the directory answers false. A later
    /// receipt of the same key on the platform in the directory stands over `id` whatever its build, signature or
    /// outside state (spec s7: a write-back never takes the place of a newer attempt): when one stands and `id` is not
    /// itself in the directory, nothing is written and the answer is false. Once it writes, it removes the check's
    /// receipts for the platform that started before `id`, of another key, or unsigned or mismatched when `id` is
    /// validly signed, whatever the narrowing says of them; newer ones stay (`write_back_when`). `parallel` is the
    /// check's `parallel` flag (spec s4): when set, only the check's lock is taken, not `.jin/lock`, so the write-back
    /// does not wait for other checks in the folder (spec s11). The caller passes its wait-report `interval` and
    /// `on_wait` callback, as for `acquire_lock`.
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
        self.write_back_when(id, parallel, interval, on_wait, &|stored| {
            stored.scope == RunScope::Whole
                && stored.receipt.outcome.verdict != Verdict::NotAvailable
                && narrowing_admits(&stored.receipt, narrowing)
        })
    }
}
