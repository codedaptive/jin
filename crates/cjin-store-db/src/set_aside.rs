use super::{recorded_first_commit::recorded_first_commit, Database};
use cjin_store::{SetAside, Store};

impl Store for Database {
    fn set_aside(&self) -> Option<SetAside> {
        self.5.clone()
    }

    fn first_commit(&self) -> Result<Option<String>, String> {
        self.read("first_commit", recorded_first_commit).map_err(|e| self.failure("first_commit", e))
    }
}
