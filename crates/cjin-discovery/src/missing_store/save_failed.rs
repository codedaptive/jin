use super::MissingStore;
use std::sync::atomic::Ordering::Relaxed;

impl MissingStore<'_> {
    pub fn save_failed(&self) -> bool {
        self.save_failed.load(Relaxed)
    }
}
