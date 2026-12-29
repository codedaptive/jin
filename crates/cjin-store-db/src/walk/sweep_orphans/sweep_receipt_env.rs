use crate::calls::{readable_call::TypedRow, row_match::row_match, unmet::{unread_stored, Unmet, PRUNE_REMOVED}};
use crate::support::{among::among, chunk::CHUNK};
use ccsrv_db::{Db, DbError, persistence_kit::{RowStore, StorageRow}};
use std::collections::{BTreeMap, HashSet};

const TABLE: &str = "receipt_caller_env";
const KEY: [&str; 2] = ["receipt", "name"];

pub(super) fn sweep_receipt_env(store: &dyn RowStore, unread: &mut Vec<Unmet>) -> Result<(), DbError> {
    let rows = store.query_projected(TABLE, &KEY, None, &[], None, None).map_err(Db::kit)?;
    let mut owners = BTreeMap::<&str, Vec<&StorageRow>>::new();
    for row in &rows {
        match row.text_in("receipt", "receipt") {
            Ok(owner) => owners.entry(owner).or_default().push(row),
            Err(reason) => remove_env(store, row, &reason, unread)?,
        }
    }
    for chunk in owners.keys().copied().collect::<Vec<_>>().chunks(CHUNK) {
        let held = store.query_projected("receipts", &["id"], Some(&among("receipts", "id", chunk)), &[], None, None).map_err(Db::kit)?;
        let held: HashSet<_> = held.iter().filter_map(|row| row.text_in("id", "id").ok()).collect();
        for &owner in chunk {
            if held.contains(owner) { continue }
            for row in &owners[owner] {
                remove_env(store, row, "its receipt is missing", unread)?;
            }
        }
    }
    Ok(())
}

fn remove_env(store: &dyn RowStore, row: &StorageRow, reason: &str, unread: &mut Vec<Unmet>) -> Result<(), DbError> {
    if store.delete(TABLE, &row_match(TABLE, row)).map_err(Db::kit)? > 0 {
        let identity = KEY.map(|name| row.get(name).cloned()).into();
        unread.push(match row.text_in("name", "name") {
            Ok(name) => unread_stored(TABLE, identity, name, PRUNE_REMOVED, reason),
            Err(_) => unread_stored(
                TABLE, identity, row.text_in("receipt", "receipt").unwrap_or("the store's environment values"),
                PRUNE_REMOVED, &format!("{reason}; its name cannot be read"),
            ),
        });
    }
    Ok(())
}

#[cfg(test)]
#[path = "sweep_receipt_env_tests.rs"]
mod tests;
