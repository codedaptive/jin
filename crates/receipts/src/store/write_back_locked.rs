use std::cmp::Ordering;
use std::fs;
use std::io;
use std::ops::ControlFlow;
use std::time::Duration;

use crate::directory::directory_fingerprint;
use crate::lock::acquire_lock;
use crate::lookup::started_order;
use crate::receipt::{key_of, RunScope, SealedReceipt, StoredReceipt, Verdict};

use super::layout::TMP;
use super::{rebuild_index, save_index, share_receipt, Store};

impl Store {
    /// Writes receipt `id` from the store into `validation/tensile/` when the directory lacks it (spec s7 write-back),
    /// replacing the same check's receipt for its platform as `publish` does, and returns whether the receipt is in
    /// the directory afterwards. Store-only kinds are never written: a run that was not `Whole`, or whose verdict is
    /// `not available`. Where a receipt of the same check, platform and key that started later is already in the
    /// directory, that one stands (spec s7): nothing is written and the answer is false, since `id` is not in the
    /// directory and the caller must not answer from it. A receipt of other code on the platform is still replaced.
    /// The first answer comes from the index as loaded (or last refreshed). The test names from its results
    /// (`test_names`) are read next, before the lock; they hash to the receipt's own list, so they are right under it
    /// too. When they cannot be read, or do not hash to it, nothing is written, the answer is false and the lock is not
    /// taken. Only when there is something to write does it take `.tensile/lock`, read the index again under it and
    /// decide again, since another run may have written the receipt, or a later one, first. The file is copied byte
    /// for byte from the store, with those names. The caller answers from the receipt when this returns true. The
    /// caller passes its wait-report `interval` and `on_wait` callback, as for `acquire_lock`.
    pub fn write_back_locked(
        &mut self,
        id: &str,
        interval: Duration,
        on_wait: &mut dyn FnMut(Duration),
    ) -> io::Result<bool> {
        if let ControlFlow::Break(answer) = decide(self, id) {
            return Ok(answer);
        }
        let Some(names) = self.test_names(id) else {
            return Ok(false);
        };
        let _held = acquire_lock(&self.lock_path(), interval, on_wait)?;
        self.refresh()?;
        let stored = match decide(self, id) {
            ControlFlow::Break(answer) => return Ok(answer),
            ControlFlow::Continue(stored) => stored,
        };
        // The stored file's exact text: re-sealing the index's receipt would drop parts and change its id.
        let text = fs::read_to_string(self.receipt_folder(&stored).join(format!("{id}.json")))?;
        let sealed = SealedReceipt { receipt: stored.receipt, text };
        share_receipt(&self.root, &self.base.join(TMP), &sealed, &names)?;
        let index = rebuild_index(&self.root, &self.base, directory_fingerprint(&self.root));
        save_index(&self.base, &index)?;
        self.index = index;
        Ok(true)
    }
}

/// `to_write`'s decision on receipt `id`, then the answer false when a later receipt of its key stands in the
/// directory on its platform.
fn decide(store: &Store, id: &str) -> ControlFlow<bool, StoredReceipt> {
    let stored = to_write(store.receipt(id))?;
    if later_same_key_stands(&store.receipts(&stored.receipt.check.id), &stored) {
        return ControlFlow::Break(false);
    }
    ControlFlow::Continue(stored)
}

/// Whether `receipts` holds one in the directory for `stored`'s platform and key that started after it (equal start
/// times: the greater id): where more than one receipt for a platform matches the code, the one that started last
/// stands (spec s7).
fn later_same_key_stands(receipts: &[StoredReceipt], stored: &StoredReceipt) -> bool {
    let key = key_of(&stored.receipt);
    receipts.iter().any(|it| {
        it.in_directory
            && it.receipt.platform == stored.receipt.platform
            && key_of(&it.receipt) == key
            && started_order(it, stored) == Ordering::Greater
    })
}

/// The answer when nothing is to be written (`Break`), else the store-only receipt to write (`Continue`). Shared is
/// `publish`'s rule: a `Whole` run whose verdict is not `not available`.
fn to_write(stored: Option<StoredReceipt>) -> ControlFlow<bool, StoredReceipt> {
    match stored {
        None => ControlFlow::Break(false),
        Some(stored) if stored.in_directory => ControlFlow::Break(true),
        Some(stored) if stored.scope != RunScope::Whole || stored.receipt.outcome.verdict == Verdict::NotAvailable => {
            ControlFlow::Break(false)
        }
        Some(stored) => ControlFlow::Continue(stored),
    }
}
