use super::Database;
use cjin_store::Unusable;
use std::sync::atomic::Ordering;
use std::time::Instant;

impl Database {
    pub(super) fn check(&self, call: &str, since: Instant) -> Result<(), String> {
        if !self.4.load(Ordering::Acquire) {
            let reason = "the store is settling older results; the next writing call continues it";
            return Err(self.3.mark(Unusable::new(reason)).to_string());
        }
        self.marked()?;
        self.deadline().check(call, since).map_err(|e| self.3.mark_budget(e).to_string())
    }
}
