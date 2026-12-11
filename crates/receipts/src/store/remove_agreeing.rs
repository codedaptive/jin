use std::collections::BTreeSet;
use std::fs;
use std::io;

use crate::directory::directory_root;
use crate::key::ReceiptKey;
use crate::lookup::agreeing_older;
use crate::platform::current_platform;

use super::{hold_index_lock, remove_unnamed_lists, ReceiptsMode, Store};

impl Store {
    pub fn remove_agreeing(&mut self, check_id: &str, key: &ReceiptKey) -> io::Result<Vec<String>> {
        if matches!(self.mode, ReceiptsMode::Local { .. } | ReceiptsMode::NotSettled) {
            return Ok(Vec::new());
        }
        let candidates = self.receipts(check_id);
        let held = hold_index_lock(&self.base)?;
        let mut removed = Vec::new();
        let mut parents = BTreeSet::from([directory_root(&self.root)]);
        for stored in agreeing_older(&candidates, key, &current_platform()) {
            let folder = self.receipt_folder(stored);
            fs::remove_file(folder.join(format!("{}.json", stored.receipt.id)))?;
            removed.push(stored.receipt.id.clone());
            if let Some(parent) = folder.parent() {
                parents.insert(parent.to_path_buf());
            }
        }
        let mut swept = 0;
        for parent in &parents {
            swept += remove_unnamed_lists(parent, check_id)?;
        }
        if removed.is_empty() && swept == 0 {
            return Ok(removed);
        }
        self.save_changed_index(Some(&held));
        Ok(removed)
    }
}
