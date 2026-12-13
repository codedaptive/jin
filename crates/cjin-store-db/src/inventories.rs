//! Inventories in the repository database.
use super::predicates::*;
use super::Database;
use ccsrv_db::text_of;
use ccsrv_db::Db;
use cjin_rows::Row;
use cjin_store::*;
use std::collections::BTreeMap;
impl Inventories for Database {
    /// Every inventory stored for `source`, one per registration key.
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String> {
        self.0
            .read(|store| {
                let mut by_key: BTreeMap<String, StoredInventory> = BTreeMap::new();
                for row in store.query("inventory", Some(&eq("inventory", "source", source)), &[], None, None).map_err(Db::kit)? {
                    let key = text_of(&row, "key");
                    let raw = text_of(&row, "tests");
                    // Older line-based listings cannot distinguish ignored cases. Relist once.
                    let Ok((tests, ignored)) = serde_json::from_str(&raw) else { continue };
                    by_key.insert(key.clone(), StoredInventory { key, rows: Vec::new(), tests, ignored });
                }
                for row in
                    store.query("inventory_rows", Some(&eq("inventory_rows", "source", source)), &[], None, None).map_err(Db::kit)?
                {
                    if let Some(inventory) = by_key.get_mut(&text_of(&row, "key")) {
                        inventory.rows.push(Row::new(&text_of(&row, "kind"), text_of(&row, "name"), text_of(&row, "hash")));
                    }
                }
                Ok(by_key.into_values().collect())
            })
            .map_err(|e| e.to_string())
    }

    /// Records the tests a complete, successful discovery of `source` listed, under its registration `key` and
    /// `rows`, in one transaction.
    fn save_inventory(&self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String]) -> Result<(), String> {
        let listed = serde_json::to_string(&(tests, ignored)).map_err(|e| e.to_string())?;
        self.0
            .write(|store| {
                let inventory = values(&[("source", source), ("key", key), ("tests", &listed)], &[("time", now_ms())]);
                store.upsert("inventory", inventory, &keys(&["source", "key"])).map_err(Db::kit)?;
                for row in rows {
                    let fields = [
                        ("source", source),
                        ("key", key),
                        ("kind", row.kind.as_str()),
                        ("name", row.name.as_str()),
                        ("hash", row.hash.as_str()),
                    ];
                    store
                        .upsert("inventory_rows", values(&fields, &[]), &keys(&["source", "key", "kind", "name"]))
                        .map_err(Db::kit)?;
                }
                Ok(())
            })
            .map_err(|e| e.to_string())
    }
}
