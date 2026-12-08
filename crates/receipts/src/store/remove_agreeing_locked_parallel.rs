use std::io;
use std::time::Duration;

use crate::directory::directory_root;
use crate::key::ReceiptKey;
use crate::lock::acquire_lock;
use crate::lookup::agreeing_older;
use crate::platform::current_platform;

use super::{unnamed_lists, Store};

impl Store {
    /// Removes `check_id`'s older receipts of this platform (`current_platform`) whose build signature does not check,
    /// when a newer valid one of this platform is kept for `key`, and the directory's lists no receipt names
    /// (`remove_agreeing`), and returns the removed receipts' ids. Older valid receipts that agree with the kept one
    /// stay. When this platform's valid receipts dispute, no newest is kept and no receipt is removed. A reach receipt
    /// is never removed, nor are other platforms' receipts.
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
        let folder = if parallel { None } else { Some(acquire_lock(&self.lock_path(), interval, on_wait)?) };
        let check = acquire_lock(&self.check_lock_path(check_id), interval, on_wait)?;
        if check.waited || folder.as_ref().is_some_and(|held| held.waited) {
            self.refresh()?;
        }
        self.remove_agreeing(check_id, key)
    }
}
