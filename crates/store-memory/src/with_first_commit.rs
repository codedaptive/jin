use super::Memory;
use cjin_store::FirstCommit;
use std::sync::PoisonError;

impl Memory {
    pub fn with_first_commit(self, id: &str) -> Memory {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).first_commit = FirstCommit::Id(id.into());
        self
    }
}
