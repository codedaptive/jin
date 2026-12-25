use super::{recorded_first_commit::recorded_first_commit, Database, FIRST_COMMIT};
use cjin_store::{SetAside, Store};

impl Store for Database {
    fn set_aside(&self) -> Option<SetAside> {
        self.5.clone()
    }

    fn first_commit(&self) -> Result<Option<String>, String> {
        if self.1 < FIRST_COMMIT {
            return Ok(None);
        }
        self.read("first_commit", recorded_first_commit).map_err(|e| self.failure("first_commit", e))
    }
}
