use super::TestBuilds;
use crate::Record;

impl TestBuilds {
    pub fn pend(&self, root: &str, now: &Record) {
        if let Some(slot) = self.slots.lock().unwrap_or_else(|e| e.into_inner()).get_mut(root) {
            slot.pending = Some(now.clone());
        }
    }
}
