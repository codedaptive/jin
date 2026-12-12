use crate::lock::LockHeld;

use super::{save_index, update_index, Store};

impl Store {
    pub(in crate::store) fn save_changed_index(&mut self, held: Option<&LockHeld>) {
        let (index, changed) = update_index(&self.root, &self.base, Some(std::mem::take(&mut self.index)), true);
        if changed && held.is_some() {
            let _ = save_index(&self.base, &index);
        }
        self.index = index;
    }
}
