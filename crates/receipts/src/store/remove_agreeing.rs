use std::collections::BTreeSet;
use std::fs;
use std::io;

use crate::directory::directory_fingerprint;
use crate::key::ReceiptKey;
use crate::lookup::agreeing_older;
use crate::platform::current_platform;

use super::{rebuild_index, remove_unnamed_lists, save_index, Store};

impl Store {
    /// Removes from the directory each receipt of this platform (`current_platform`) that a newer valid one of this
    /// platform makes redundant for `key` (`agreeing_older`; spec s7: a whole run replaces only its own platform's
    /// receipt), each from the folder `receipt_folder` finds it in, `check_id`'s folder or its legacy folder; then,
    /// for each place a receipt was removed from (the directory or the store), each list that no remaining receipt in
    /// the check's folders there names, the hashed and the legacy one; then builds the index again and saves it, as
    /// `publish` does. Returns the ids removed. A receipt whose build signature does not check never makes another
    /// redundant, and is removed when it is older than the valid newest kept; its list then goes
    /// as any removed receipt's does, by the rule above for unnamed lists. When this platform's valid receipts
    /// dispute, no newest is kept and nothing is removed. A reach receipt is never removed, nor are other platforms'
    /// receipts. When none is redundant it returns at once and touches nothing: lists are files
    /// `directory_fingerprint` hashes, so removing one would leave the saved index stale, and a list this call did
    /// not orphan is left to `publish`'s `share_receipt`, which clears unnamed lists too. The caller holds the
    /// folder's lock, as for `publish`: `remove_agreeing_locked` takes that lock before calling it, and skips both
    /// lock and call when nothing would be removed.
    pub fn remove_agreeing(&mut self, check_id: &str, key: &ReceiptKey) -> io::Result<Vec<String>> {
        let candidates = self.receipts(check_id);
        let mut removed = Vec::new();
        let mut parents = BTreeSet::new();
        for stored in agreeing_older(&candidates, key, &current_platform()) {
            let folder = self.receipt_folder(stored);
            fs::remove_file(folder.join(format!("{}.json", stored.receipt.id)))?;
            removed.push(stored.receipt.id.clone());
            if let Some(parent) = folder.parent() {
                parents.insert(parent.to_path_buf());
            }
        }
        if removed.is_empty() {
            return Ok(removed);
        }
        for parent in &parents {
            remove_unnamed_lists(parent, check_id)?;
        }
        let index = rebuild_index(&self.root, &self.base, directory_fingerprint(&self.root));
        save_index(&self.base, &index)?;
        self.index = index;
        Ok(removed)
    }
}
