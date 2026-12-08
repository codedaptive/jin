use std::io;
use std::time::Duration;

use crate::lookup::Narrowing;

use super::Store;

impl Store {
    /// `write_back_narrowed_locked_parallel` for a check that is not parallel: it takes `.jin/lock`, then the check's
    /// lock.
    pub fn write_back_narrowed_locked(
        &mut self,
        id: &str,
        narrowing: &Narrowing,
        interval: Duration,
        on_wait: &mut dyn FnMut(Duration),
    ) -> io::Result<bool> {
        self.write_back_narrowed_locked_parallel(id, narrowing, false, interval, on_wait)
    }
}
