use std::io;
use std::time::Duration;

use crate::key::ReceiptKey;

use super::Store;

impl Store {
    /// `remove_agreeing_locked_parallel` for a check that is not `parallel`: it removes `check_id`'s older unsigned or
    /// mismatched receipts of this platform that a newer valid one makes removable for `key`, and the directory's
    /// lists no receipt names, under the folder's lock and then the check's lock (`check_lock_path`), and returns the
    /// removed receipts' ids. Older valid receipts that agree with the kept one stay. When there is nothing to remove
    /// it takes no lock and writes nothing. The caller passes its wait-report `interval` and `on_wait` callback, as
    /// for `acquire_lock`, for both locks.
    pub fn remove_agreeing_locked(
        &mut self,
        check_id: &str,
        key: &ReceiptKey,
        interval: Duration,
        on_wait: &mut dyn FnMut(Duration),
    ) -> io::Result<Vec<String>> {
        self.remove_agreeing_locked_parallel(check_id, key, false, interval, on_wait)
    }
}
