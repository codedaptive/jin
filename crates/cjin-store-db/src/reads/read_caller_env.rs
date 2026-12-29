use super::read_receipt::select_by_id;
use crate::support::digested_value_cell::digested_value_cell;
use crate::support::predicates::eq;
use crate::Database;
use ccsrv_db::persistence_kit::TypedValue;
use cjin_store::{caller_env, CallerEnv};

impl Database {
    pub(super) fn read_caller_env(&self, id: &str) -> Result<Option<CallerEnv>, String> {
        let found = self.read_with_metadata("caller_env_of_receipt", Some(id), |store, unread| {
            select_by_id(store, eq("receipts", "id", id), unread)
        })?;
        Ok(found.map(|(_, env, _)| caller_env(&env)))
    }
}

pub(super) fn blob_digest(cell: Option<&TypedValue>) -> Option<TypedValue> {
    cell.filter(|cell| matches!(cell, TypedValue::Blob(_))).and_then(digested_value_cell)
}

#[cfg(test)]
#[path = "read_caller_env_tests.rs"]
mod tests;
