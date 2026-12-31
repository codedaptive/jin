use super::Database;
use std::time::Instant;

impl Database {
    pub(super) fn check(&self, call: &str, since: Instant) -> Result<(), String> {
        self.ready()?;
        self.deadline().check(call, since).map_err(|e| self.3.mark_budget(e).to_string())
    }
}
