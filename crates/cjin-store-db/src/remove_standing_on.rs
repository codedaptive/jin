use super::predicates::eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{text_of, Db, DbError};
use std::collections::BTreeSet;

pub(super) fn remove_standing_on(store: &dyn RowStore, tests: &[&str]) -> Result<(), DbError> {
    let mut doomed = BTreeSet::new();
    let mut next = Vec::new();
    for test in tests {
        for row in store.query("receipt_tests", Some(&eq("receipt_tests", "test", test)), &[], None, None).map_err(Db::kit)? {
            next.push(text_of(&row, "receipt"));
        }
    }
    while let Some(id) = next.pop() {
        if !doomed.insert(id.clone()) {
            continue;
        }
        for row in store.query("receipt_children", Some(&eq("receipt_children", "child", &id)), &[], None, None).map_err(Db::kit)? {
            next.push(text_of(&row, "receipt"));
        }
    }
    for id in &doomed {
        super::delete_receipt::delete_receipt(store, id)?;
    }
    Ok(())
}
