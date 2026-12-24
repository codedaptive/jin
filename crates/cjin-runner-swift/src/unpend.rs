use super::TestBuilds;

impl TestBuilds {
    pub(crate) fn unpend(&self, root: &str) {
        if let Some(slot) = self.slots.lock().unwrap_or_else(|e| e.into_inner()).get_mut(root) {
            slot.pending = None;
        }
    }
}
