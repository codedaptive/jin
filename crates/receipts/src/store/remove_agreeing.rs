use std::collections::BTreeSet;
use std::fs;
use std::io;

use crate::directory::directory_root;
use crate::key::ReceiptKey;
use crate::lookup::agreeing_older;
use crate::platform::current_platform;

use super::{hold_index_lock, remove_unnamed_lists, save_index, update_index, Store};

impl Store {
    /// Removes from the directory each receipt of this platform (`current_platform`) that a newer valid one of this
    /// platform makes redundant for `key` (`agreeing_older`; spec s7: a whole run replaces only its own platform's
    /// receipt), each from the folder `receipt_folder` finds it in, `check_id`'s folder or its legacy folder; then
    /// removes each list that no remaining receipt in the check's folders names (`remove_unnamed_lists`), once in the
    /// directory and once in each other place a receipt was removed from (the store); then updates the index (the
    /// store's copies read again, each directory file only when its stamp changed or is racy (`update_index`)) and
    /// saves it, as `publish` does.
    /// Returns the ids removed. The directory is always swept, so a rerun that answers from it tidies a list a killed
    /// share left (spec s7). A receipt whose build signature does not check never makes another redundant, and is
    /// removed when it is older than the valid newest kept. When this platform's valid receipts dispute, no newest is
    /// kept and no receipt is removed. A reach receipt is never removed, nor are other platforms' receipts. When no
    /// receipt is removed and no list is swept it returns at once and leaves the index as it is; otherwise the index
    /// is written. The caller holds the folder's lock and the check's lock (`check_lock_path`), as for `publish`:
    /// `remove_agreeing_locked` takes them before calling it, and skips locks and call when there is nothing to
    /// remove. It takes the index lock (`hold_index_lock`) itself, around the removals, the sweep and the index save.
    pub fn remove_agreeing(&mut self, check_id: &str, key: &ReceiptKey) -> io::Result<Vec<String>> {
        let candidates = self.receipts(check_id);
        let _held = hold_index_lock(&self.base)?;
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
        let (index, _) = update_index(&self.root, &self.base, Some(std::mem::take(&mut self.index)), true);
        let saved = save_index(&self.base, &index);
        self.index = index;
        saved?;
        Ok(removed)
    }
}
