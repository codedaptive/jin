use std::collections::BTreeSet;
use std::fs;
use std::io;

use crate::directory::directory_root;
use crate::key::ReceiptKey;
use crate::lookup::agreeing_older;
use crate::platform::current_platform;

use super::{hold_index_lock, remove_unnamed_lists, save_index, update_index, Store};

impl Store {
    /// Removes from the directory each older receipt of this platform (`current_platform`), of any key and any scope,
    /// `not available` aside, whose build signature does not check, or, for a reach receipt, whose carried base receipt
    /// is not validly signed, when a newer valid one of this platform is kept for `key` (`agreeing_older`; spec s7: a
    /// valid signed newest gets the older unsigned or mismatched receipts of its check and platform removed), each from
    /// the folder `receipt_folder` finds it in, `check_id`'s folder or its legacy folder; then removes each list that
    /// no remaining receipt in the check's folders names (`remove_unnamed_lists`), in the directory only (the check's
    /// folder and its legacy folder, both under `validation/jin/`); then updates the index (the store's copies read
    /// again, each directory file only when its stamp changed or is racy (`update_index`)), saved when an entry
    /// changed, as `publish_staged` does; a save that fails leaves `index.json` as it was and is not the call's error.
    /// Returns the ids removed. The directory is always swept, so a rerun that answers from it tidies a list a killed
    /// share left (spec s7). Older valid receipts that agree with the kept one stay, whatever their key, and an
    /// unsigned or mismatched receipt never causes another to be removed. When the valid receipts of `key` on this
    /// platform that answer dispute, no newest is kept and no receipt is removed. A valid reach receipt is never
    /// removed, nor are other platforms' receipts. When no receipt is removed and no list is swept it returns at once
    /// and leaves the index as it is; otherwise the index is updated as above. The caller holds the check's lock
    /// (`check_lock_path`), and the folder's lock too unless the check is `parallel`: `remove_agreeing_locked_parallel`
    /// takes them before calling it, and skips locks and call when there is nothing to remove. It takes the index lock
    /// (`hold_index_lock`) itself, around the removals, the sweep and the index update, so a caller never holds it.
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
        let (index, changed) = update_index(&self.root, &self.base, Some(std::mem::take(&mut self.index)), true);
        if changed {
            // Spec s7: an index that cannot be saved is left as it was and a later call builds it again.
            let _ = save_index(&self.base, &index);
        }
        self.index = index;
        Ok(removed)
    }
}
