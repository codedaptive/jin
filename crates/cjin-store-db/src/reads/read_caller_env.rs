use crate::support::predicates::eq;
use crate::Database;
use cjin_store::{caller_env, CallerEnv};

impl Database {
    pub(super) fn read_caller_env(&self, id: &str) -> Result<Option<CallerEnv>, String> {
        Ok(self.read_receipt("caller_env_of_receipt", eq("receipts", "id", id))?
            .map(|(_, env, _)| caller_env(&env)))
    }
}
