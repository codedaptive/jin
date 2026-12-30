use super::registered_keys::registered_keys;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;
use std::collections::BTreeSet;

pub(super) fn held_keys(store: &dyn RowStore, scope: &str, owner: &str, key: Option<String>) -> Result<BTreeSet<String>, DbError> {
    match key {
        Some(key) => Ok([key].into()),
        None if scope == "test" => registered_keys(store, owner),
        None => Ok(BTreeSet::new()),
    }
}

#[cfg(test)]
#[path = "held_keys_tests.rs"]
mod tests;
