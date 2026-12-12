use std::cmp::Ordering;
use std::fs;
use std::io;
use std::ops::ControlFlow;
use std::time::Duration;

use crate::lock::take_run_locks;
use crate::lookup::started_order;
use crate::receipt::{key_of, SealedReceipt, StoredReceipt};

use super::layout::TMP_DIR;
use super::{hold_index_lock, share_receipt, PublishError, ReceiptsMode, Store};

impl Store {
    pub(super) fn write_back_when(
        &mut self,
        id: &str,
        parallel: bool,
        interval: Duration,
        on_wait: &mut dyn FnMut(Duration),
        writable: &dyn Fn(&StoredReceipt) -> bool,
        stands_over: &dyn Fn(&StoredReceipt) -> bool,
    ) -> io::Result<bool> {
        if matches!(self.mode, ReceiptsMode::Local { .. }) {
            return Ok(self.receipt(id).is_some_and(|stored| stored.in_directory));
        }
        let check_id = match decide(self, id, writable, stands_over) {
            ControlFlow::Break(answer) => return Ok(answer),
            ControlFlow::Continue(stored) => stored.receipt.check.id,
        };
        let Some(names) = self.test_names(id) else {
            return Ok(false);
        };
        if self.mode == ReceiptsMode::NotSettled {
            return Err(io::Error::other(PublishError::NotSettled));
        }
        let _locks = take_run_locks(&self.lock_path(), &self.check_lock_path(&check_id), parallel, interval, on_wait)?;
        self.refresh();
        let stored = match decide(self, id, writable, stands_over) {
            ControlFlow::Break(answer) => return Ok(answer),
            ControlFlow::Continue(stored) => stored,
        };
        let text = fs::read_to_string(self.receipt_folder(&stored).join(format!("{id}.json")))?;
        let sealed = SealedReceipt { receipt: stored.receipt, text };
        let held = hold_index_lock(&self.base).ok();
        share_receipt(&self.root, &self.base.join(TMP_DIR), &sealed, &names, true)?;
        self.save_changed_index(held.as_ref());
        drop(held);
        Ok(true)
    }
}

fn decide(
    store: &Store,
    id: &str,
    writable: &dyn Fn(&StoredReceipt) -> bool,
    stands_over: &dyn Fn(&StoredReceipt) -> bool,
) -> ControlFlow<bool, StoredReceipt> {
    let stored = to_write(store.receipt(id), writable)?;
    if later_same_key_stands(&store.receipts(&stored.receipt.check.id), &stored, stands_over) {
        return ControlFlow::Break(false);
    }
    ControlFlow::Continue(stored)
}

fn later_same_key_stands(
    receipts: &[StoredReceipt],
    stored: &StoredReceipt,
    stands_over: &dyn Fn(&StoredReceipt) -> bool,
) -> bool {
    let key = key_of(&stored.receipt);
    receipts.iter().any(|it| {
        it.in_directory
            && it.receipt.platform == stored.receipt.platform
            && key_of(&it.receipt) == key
            && started_order(it, stored) == Ordering::Greater
            && stands_over(it)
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
