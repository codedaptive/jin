use std::io;

use crate::key::ReceiptKey;

use super::{dead_marks, remove_if_present, Store};

impl Store {
    /// Removes the marks for this check and key whose process is gone, after a run of that key has finished:
    /// the run they stood for has now been made. Live marks and other keys' marks stay.
    pub fn clear_dead_marks(&self, check_id: &str, key: &ReceiptKey) -> io::Result<()> {
        for mark in dead_marks(&self.base, check_id, key) {
            remove_if_present(&mark)?;
        }
        Ok(())
    }
}
