use std::cmp::Ordering;
use std::fs;
use std::io;
use std::ops::ControlFlow;
use std::time::Duration;

use crate::lock::take_run_locks;
use crate::lookup::started_order;
use crate::receipt::{key_of, SealedReceipt, StoredReceipt};

use super::layout::TMP;
use super::{hold_index_lock, share_receipt, Store};

impl Store {
    /// Writes receipt `id` from the store into `validation/jin/` (spec s7 write-back) when the directory lacks it and
    /// `writable` accepts it, and returns whether the receipt is in the directory afterwards. A receipt already in the
    /// directory answers true; one `writable` refuses answers false. Where a receipt of the same check, platform and
    /// key that started later is already in the directory, that one stands whatever its build, signature or outside
    /// state (spec s7: a write-back never takes the place of a newer attempt): nothing is written and the answer is
    /// false, since `id` is not in the directory and the caller must not answer from it. The write removes the same
    /// check's receipts for the platform that started before it, of another key, or unsigned or mismatched when `id`
    /// is validly signed (`share_receipt` with `newer_stay`); newer ones and validly signed same-key ones stay.
    /// The first answer comes from the index as loaded (or last refreshed). The test names from its results
    /// (`test_names`) are read next, before the lock; they hash to the receipt's own list, so they are right under it
    /// too. When they cannot be read, or do not hash to it, nothing is written, the answer is false and no lock is
    /// taken. Only when there is something to write does it take `.jin/lock` unless `parallel` (spec s11), then the
    /// receipt's check's lock (`check_lock_path`), read the index again under them and decide again, since another
    /// run may have written the receipt, or a later one, first. The file is copied byte for byte from the store, with
    /// those names, and the index updated, under the index lock (`hold_index_lock`) when it can be taken
    /// (`save_changed_index`): it is saved when an entry changed, and a save that fails leaves `index.json` as it was.
    /// When the index lock cannot be taken, the file is still copied and the index updated but not saved, as with a
    /// failed save; the answer is still true and neither is the call's error. `interval` and
    /// `on_wait` are the caller's, as for `acquire_lock`, for the folder's and the check's lock.
    pub(super) fn write_back_when(
        &mut self,
        id: &str,
        parallel: bool,
        interval: Duration,
        on_wait: &mut dyn FnMut(Duration),
        writable: &dyn Fn(&StoredReceipt) -> bool,
    ) -> io::Result<bool> {
        let check_id = match decide(self, id, writable) {
            ControlFlow::Break(answer) => return Ok(answer),
            ControlFlow::Continue(stored) => stored.receipt.check.id,
        };
        let Some(names) = self.test_names(id) else {
            return Ok(false);
        };
        let _locks = take_run_locks(&self.lock_path(), &self.check_lock_path(&check_id), parallel, interval, on_wait)?;
        self.refresh();
        let stored = match decide(self, id, writable) {
            ControlFlow::Break(answer) => return Ok(answer),
            ControlFlow::Continue(stored) => stored,
        };
        // The stored file's exact text: re-sealing the index's receipt would drop its covered files and later parts
        // and change its id.
        let text = fs::read_to_string(self.receipt_folder(&stored).join(format!("{id}.json")))?;
        let sealed = SealedReceipt { receipt: stored.receipt, text };
        // Spec s7: an index lock that cannot be taken skips only the index save; when taken it is held around
        // the share too, as in `publish_from`, so another check's list sweep never removes this one's new list.
        let held = hold_index_lock(&self.base).ok();
        share_receipt(&self.root, &self.base.join(TMP), &sealed, &names, true)?;
        self.save_changed_index(held.as_ref());
        drop(held);
        Ok(true)
    }
}

/// `to_write`'s decision on receipt `id`, then the answer false when a later receipt of its key is in the directory on
/// its platform, whatever its build, signature or outside state.
fn decide(store: &Store, id: &str, writable: &dyn Fn(&StoredReceipt) -> bool) -> ControlFlow<bool, StoredReceipt> {
    let stored = to_write(store.receipt(id), writable)?;
    if later_same_key_stands(&store.receipts(&stored.receipt.check.id), &stored) {
        return ControlFlow::Break(false);
    }
    ControlFlow::Continue(stored)
}

/// Whether `receipts` holds one in the directory for `stored`'s platform and key that started after it (equal start
/// times: the greater id), whatever its build, signature or outside state: where more than one receipt for a platform
/// matches the code, the one that started last stands (spec s7).
fn later_same_key_stands(receipts: &[StoredReceipt], stored: &StoredReceipt) -> bool {
    let key = key_of(&stored.receipt);
    receipts.iter().any(|it| {
        it.in_directory
            && it.receipt.platform == stored.receipt.platform
            && key_of(&it.receipt) == key
            && started_order(it, stored) == Ordering::Greater
    })
}

/// The answer when nothing is to be written (`Break`), else the store-only receipt to write (`Continue`): unknown
/// is false, already in the directory is true, one `writable` refuses is false.
fn to_write(
    stored: Option<StoredReceipt>,
    writable: &dyn Fn(&StoredReceipt) -> bool,
) -> ControlFlow<bool, StoredReceipt> {
    match stored {
        None => ControlFlow::Break(false),
        Some(stored) if stored.in_directory => ControlFlow::Break(true),
        Some(stored) if !writable(&stored) => ControlFlow::Break(false),
        Some(stored) => ControlFlow::Continue(stored),
    }
}
