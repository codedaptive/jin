use std::fs;
use std::io;

use crate::directory::{check_dir, directory_fingerprint};
use crate::key::ReceiptKey;
use crate::lookup::agreeing_older;
use crate::platform::current_platform;

use super::{rebuild_index, remove_unnamed_lists, save_index, Store};

impl Store {
    /// Removes from `check_id`'s folder of the directory each receipt of this platform (`current_platform`) that a
    /// newer agreeing one of this platform makes redundant for `key` (`agreeing_older`; spec s7: a whole run
    /// replaces only its own platform's receipt), then each list no remaining receipt there names; then builds the
    /// index again and saves it, as `publish` does. Returns the ids removed. Only receipts whose build signature
    /// checks take part: one that does not is never removed and makes nothing redundant. This platform's disputed
    /// receipts are all kept, and other platforms' receipts are never removed. When none is redundant
    /// it returns at once and touches nothing: lists are files `directory_fingerprint` hashes, so removing one would
    /// leave the saved index stale, and a list this call did not orphan is left to `publish`'s `share_receipt`,
    /// which clears unnamed lists too. The caller holds the folder's lock, as for `publish`:
    /// `remove_agreeing_locked` takes that lock before calling it, and skips both lock and call when nothing would
    /// be removed.
    pub fn remove_agreeing(&mut self, check_id: &str, key: &ReceiptKey) -> io::Result<Vec<String>> {
        let candidates = self.receipts(check_id);
        let folder = check_dir(&self.root, check_id);
        let mut removed = Vec::new();
        for stored in agreeing_older(&candidates, key, &current_platform()) {
            fs::remove_file(folder.join(format!("{}.json", stored.receipt.id)))?;
            removed.push(stored.receipt.id.clone());
        }
        if removed.is_empty() {
            return Ok(removed);
        }
        remove_unnamed_lists(&folder)?;
        let index = rebuild_index(&self.root, &self.base, directory_fingerprint(&self.root));
        save_index(&self.base, &index)?;
        self.index = index;
        Ok(removed)
    }
}
