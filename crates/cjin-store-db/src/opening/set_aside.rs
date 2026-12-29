use super::{recorded_first_commit::recorded_first_commit, unread_first_commit::unread_first_commit};
use crate::Database;
use cjin_store::{FirstCommit, SetAside, Store};

impl Store for Database {
    fn set_aside(&self) -> Option<SetAside> {
        self.5.clone()
    }

    fn first_commit(&self) -> Result<FirstCommit, String> {
        let recorded = self.read("first_commit", recorded_first_commit).map_err(|e| self.failure("first_commit", e))?;
        if let FirstCommit::Unreadable(reason) = &recorded {
            self.meet(vec![unread_first_commit(reason)]);
        }
        Ok(recorded)
    }
}
