use super::owner_words::owner_words;
use super::predicates::eq;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, Unmet, LISTED_AGAIN};
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use ccsrv_db::{Db, DbError};
use std::collections::BTreeMap;

type Associations = BTreeMap<String, Result<Vec<(String, String)>, String>>;

pub(crate) fn inventory_files(store: &dyn RowStore, source: &str, unread: &mut Vec<Unmet>) -> Result<Associations, DbError> {
    let which = eq("inventory_files", "source", source);
    let rows = store.query("inventory_files", Some(&which), &[], None, None).map_err(Db::kit)?;
    Ok(associations(rows, source, unread))
}

fn associations(rows: Vec<StorageRow>, source: &str, unread: &mut Vec<Unmet>) -> Associations {
    let mut files = BTreeMap::new();
    for row in rows {
        match row.text_in("key", "key") {
            Ok(key) => {
                let pairs = row.text_in("files", "test files").and_then(|text| {
                    serde_json::from_str(text).map_err(|_| "its test files cannot be decoded".to_string())
                });
                files.insert(key.into(), pairs);
            }
            Err(reason) => {
                let identity = ["source", "key"].map(|column| row.get(column).cloned());
                unread.push(unread_stored("inventory_files", identity.into(), &owner_words("inventory", source), LISTED_AGAIN, &reason));
            }
        }
    }
    files
}

#[cfg(test)]
#[path = "inventory_files_tests.rs"]
mod tests;
