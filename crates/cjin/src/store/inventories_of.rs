//! A discovery source's stored inventories.

use super::predicates::eq;
use crate::rows::Row;
use ccsrv_db::{text_of, Db};
use std::collections::BTreeMap;

/// One stored discovery: its registration rows and the tests it listed.
pub struct StoredInventory {
    pub key: String,
    pub rows: Vec<Row>,
    pub tests: Vec<String>,
}

/// Every inventory stored for `source`, one per registration key.
pub fn inventories_of(db: &Db, source: &str) -> Result<Vec<StoredInventory>, String> {
    db.read(|store| {
        let mut by_key: BTreeMap<String, StoredInventory> = BTreeMap::new();
        for row in store.query("inventory", Some(&eq("inventory", "source", source)), &[], None, None).map_err(Db::kit)? {
            let key = text_of(&row, "key");
            let tests = text_of(&row, "tests").lines().map(str::to_string).collect();
            by_key.insert(key.clone(), StoredInventory { key, rows: Vec::new(), tests });
        }
        for row in store.query("inventory_rows", Some(&eq("inventory_rows", "source", source)), &[], None, None).map_err(Db::kit)? {
            if let Some(inventory) = by_key.get_mut(&text_of(&row, "key")) {
                inventory.rows.push(Row::new(&text_of(&row, "kind"), text_of(&row, "name"), text_of(&row, "hash")));
            }
        }
        Ok(by_key.into_values().collect())
    })
    .map_err(|e| e.to_string())
}
