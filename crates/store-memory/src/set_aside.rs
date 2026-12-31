use super::Memory;
use cjin_store::{FirstCommit, SetAside, Store};

impl Store for Memory {
    fn set_aside(&self) -> Option<SetAside> {
        self.4.clone()
    }
    fn first_commit(&self) -> Result<FirstCommit, String> {
        self.access("first_commit", true, |state| Ok(state.first_commit.clone()))
    }
}
