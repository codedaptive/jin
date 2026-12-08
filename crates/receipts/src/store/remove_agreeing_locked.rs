use std::io;
use std::time::Duration;

use crate::directory::directory_root;
use crate::key::ReceiptKey;
use crate::lock::acquire_lock;
use crate::lookup::agreeing_older;
use crate::platform::current_platform;

use super::{unnamed_lists, Store};

impl Store {
    /// Removes `check_id`'s receipts of this platform (`current_platform`) that a newer valid one of this
    /// platform makes redundant for `key`, and the directory's lists no receipt names (`remove_agreeing`), under the
    /// folder's run lock and the check's lock (`check_lock_path`), and returns the removed receipts' ids. A receipt
    /// whose build signature does not check never makes another redundant, and is removed when it is older than the
    /// valid newest kept. When this platform's valid receipts dispute, no newest is kept and no receipt is removed. A
    /// reach receipt is never removed, nor are other platforms' receipts. It first asks, without the lock, whether
    /// `agreeing_older` finds anything to remove (reading the store's index as loaded, or last refreshed) and whether
    /// the directory holds a list no receipt names (`unnamed_lists`, read from the files). When neither does it returns no ids at once: it takes no lock,
    /// waits behind no running check and writes nothing. Otherwise, a receipt or an unnamed list to tidy, it takes
    /// the folder's lock, then the check's, reads the index again when another caller held either first, and calls
    /// `remove_agreeing`, which checks again under them, and writes the index, under the index lock, when it removes
    /// a receipt or a list. The locks are let go on return. The caller passes its wait-report `interval` and
    /// `on_wait` callback, as for `acquire_lock`, for both locks.
    pub fn remove_agreeing_locked(
        &mut self,
        check_id: &str,
        key: &ReceiptKey,
        interval: Duration,
        on_wait: &mut dyn FnMut(Duration),
    ) -> io::Result<Vec<String>> {
        if agreeing_older(&self.receipts(check_id), key, &current_platform()).is_empty()
            && unnamed_lists(&directory_root(&self.root), check_id).is_empty()
        {
            return Ok(Vec::new());
        }
        let folder = acquire_lock(&self.lock_path(), interval, on_wait)?;
        let check = acquire_lock(&self.check_lock_path(check_id), interval, on_wait)?;
        if folder.waited || check.waited {
            self.refresh()?;
        }
        self.remove_agreeing(check_id, key)
    }
}
