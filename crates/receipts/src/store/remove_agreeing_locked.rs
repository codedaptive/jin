use std::io;
use std::time::Duration;

use crate::key::ReceiptKey;
use crate::lock::acquire_lock;
use crate::lookup::agreeing_older;
use crate::platform::current_platform;

use super::Store;

impl Store {
    /// Removes `check_id`'s receipts of this platform (`current_platform`) that a newer valid one of this
    /// platform makes redundant for `key` (`remove_agreeing`) under the folder's run lock, and returns their ids.
    /// A receipt whose build signature does not check never makes another redundant, and is removed when it is older
    /// than the valid newest kept. When this platform's valid receipts dispute, no newest is kept and nothing is
    /// removed. A reach receipt is never removed, nor are other platforms' receipts. It first asks,
    /// without the lock, whether `agreeing_older` finds anything to remove; that early answer reads the store's
    /// index as loaded (or last refreshed). When nothing would be removed it returns no ids at once: it takes no
    /// lock, waits behind no running check and writes nothing. Otherwise it takes the lock, reads the index again
    /// when another caller held the lock first, and calls `remove_agreeing`, which checks again under the lock. The
    /// lock is let go on return. The caller passes its wait-report `interval` and `on_wait` callback, as for
    /// `acquire_lock`.
    pub fn remove_agreeing_locked(
        &mut self,
        check_id: &str,
        key: &ReceiptKey,
        interval: Duration,
        on_wait: &mut dyn FnMut(Duration),
    ) -> io::Result<Vec<String>> {
        if agreeing_older(&self.receipts(check_id), key, &current_platform()).is_empty() {
            return Ok(Vec::new());
        }
        let held = acquire_lock(&self.lock_path(), interval, on_wait)?;
        if held.waited {
            self.refresh()?;
        }
        self.remove_agreeing(check_id, key)
    }
}
