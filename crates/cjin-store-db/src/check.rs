use super::Database;
use std::time::Instant;

impl Database {
    pub(super) fn check(&self, call: &str, since: Instant) -> Result<(), String> {
        if let Some(first) = self.3.get() {
            return Err(first.to_string());
        }
        self.deadline().check(call, since).map_err(|e| self.3.get_or_init(|| e).to_string())
    }
}
