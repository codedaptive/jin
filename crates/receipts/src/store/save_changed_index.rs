use crate::lock::LockHeld;

use super::{save_index, update_index, Store};

impl Store {
    /// Updates the index after a write to the store or the directory (`update_index` with `wrote` set); the updated
    /// index is the store's from then on. It is saved only when an entry changed and `held` is given; a save that
    /// fails leaves `index.json` as it was and is not an error (spec s7: a later call builds it again). It never takes
    /// the index lock (`hold_index_lock`), which is not re-entrant: `held` is the caller's proof that it holds the lock
    /// around its own write and this update. With `None`, a lock that could not be taken, the index is updated in
    /// memory and `index.json` is left as it was, as with a failed save.
    pub(super) fn save_changed_index(&mut self, held: Option<&LockHeld>) {
        let (index, changed) = update_index(&self.root, &self.base, Some(std::mem::take(&mut self.index)), true);
        if changed && held.is_some() {
            let _ = save_index(&self.base, &index);
        }
        self.index = index;
    }
}
