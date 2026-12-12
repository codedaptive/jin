use std::io;
use std::time::Duration;

use crate::key::ReceiptKey;
use crate::lookup::Narrowing;

use super::Store;

impl Store {
    pub fn write_back_narrowed_locked_parallel_for_key(
        &mut self,
        id: &str,
        key: &ReceiptKey,
        narrowing: &Narrowing,
        parallel: bool,
        interval: Duration,
        on_wait: &mut dyn FnMut(Duration),
    ) -> io::Result<bool> {
        self.write_back_narrowed(id, Some(key), narrowing, parallel, interval, on_wait)
    }
}
