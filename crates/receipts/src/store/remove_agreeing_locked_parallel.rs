use std::io;
use std::time::Duration;

use crate::directory::directory_root;
use crate::key::ReceiptKey;
use crate::lock::take_run_locks;
use crate::lookup::agreeing_older;
use crate::platform::current_platform;

use super::{unnamed_lists, ReceiptsMode, Store};

impl Store {
    pub fn remove_agreeing_locked_parallel(
        &mut self,
        check_id: &str,
        key: &ReceiptKey,
        parallel: bool,
        interval: Duration,
        on_wait: &mut dyn FnMut(Duration),
    ) -> io::Result<Vec<String>> {
        if matches!(self.mode, ReceiptsMode::Local { .. } | ReceiptsMode::NotSettled) {
            return Ok(Vec::new());
        }
        if agreeing_older(&self.receipts(check_id), key, &current_platform()).is_empty()
            && unnamed_lists(&directory_root(&self.root), check_id).is_empty()
        {
            return Ok(Vec::new());
        }
        let locks = take_run_locks(&self.lock_path(), &self.check_lock_path(check_id), parallel, interval, on_wait)?;
        if locks.waited {
            self.refresh();
        }
        self.remove_agreeing(check_id, key)
    }
}
