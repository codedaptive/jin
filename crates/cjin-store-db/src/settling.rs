use super::Database;
use cjin_store::Unusable;
use std::sync::atomic::Ordering;

impl Database {
    pub(super) fn settling(&self) -> Result<(), String> {
        if self.4.load(Ordering::Acquire) {
            return Ok(());
        }
        let reason = "the store is settling older results; the next writing call continues it, or ccjin prune settles it now";
        Err(self.3.mark(Unusable::new(reason)).to_string())
    }
}

#[cfg(test)]
#[path = "settling_tests.rs"]
mod tests;
