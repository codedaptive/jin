use std::io;
use std::time::Duration;

use crate::directory::directory_root;
use crate::key::ReceiptKey;
use crate::lock::take_run_locks;
use crate::lookup::agreeing_older;
use crate::platform::current_platform;

use super::{unnamed_lists, Store};

impl Store {
    /// Removes `check_id`'s older receipts of this platform (`current_platform`), of any key and any scope,
    /// `not available` aside, whose build signature does not check, or, for a reach receipt, whose carried base receipt
    /// is not validly signed, when a newer valid one of this platform is kept for `key`, and the directory's lists no
    /// receipt names (`remove_agreeing`), and returns the removed receipts' ids. Older valid receipts that agree with
    /// the kept one stay. When the valid receipts of `key` on this platform that answer dispute, no newest is kept and
    /// no receipt is removed. A valid reach receipt is never removed, nor are other platforms' receipts.
    ///
    /// It first asks, without a lock, whether `agreeing_older` finds anything to remove (reading the store's index as
    /// loaded, or last refreshed) and whether the directory holds a list no receipt names (`unnamed_lists`, read from
    /// the files). When neither does it returns no ids at once: it takes no lock, waits behind no running check and
    /// writes nothing. Otherwise it takes its locks (spec s11): a `parallel` check takes only the check's lock
    /// (`check_lock_path`), so it never waits for other checks in the folder; any other check takes the folder's
    /// lock (`lock_path`), then the check's. It reads the index again when another caller held a lock first, and
    /// calls `remove_agreeing`, which checks again under them and takes the index lock itself; the index lock is
    /// never taken here, since a second hold of it from this process would wait on the first. The locks are let go
    /// on return. The caller passes its wait-report `interval` and `on_wait` callback, as for `acquire_lock`, for
    /// each lock.
    pub fn remove_agreeing_locked_parallel(
        &mut self,
        check_id: &str,
        key: &ReceiptKey,
        parallel: bool,
        interval: Duration,
        on_wait: &mut dyn FnMut(Duration),
    ) -> io::Result<Vec<String>> {
        if agreeing_older(&self.receipts(check_id), key, &current_platform()).is_empty()
            && unnamed_lists(&directory_root(&self.root), check_id).is_empty()
        {
            return Ok(Vec::new());
        }
        let locks = take_run_locks(&self.lock_path(), &self.check_lock_path(check_id), parallel, interval, on_wait)?;
        if locks.waited {
            self.refresh()?;
        }
        self.remove_agreeing(check_id, key)
    }
}
