use super::Database;
use std::time::Instant;

impl Database {
    pub(super) fn check(&self, call: &str, since: Instant) -> Result<(), String> {
        self.marked()?;
        self.deadline().check(call, since).map_err(|e| self.3.get_or_init(|| e).to_string())
    }

    pub(super) fn marked(&self) -> Result<(), String> {
        match self.3.get() {
            Some(first) => Err(first.to_string()),
            None => Ok(()),
        }
    }
}
