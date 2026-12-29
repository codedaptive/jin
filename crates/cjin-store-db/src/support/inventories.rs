use super::predicates::*;
use crate::Database;
use ccsrv_db::{text_of, Db};
use cjin_rows::Row;
use cjin_store::*;
use super::set_cache::SetCache;
use std::collections::BTreeMap;

type Listed = (Vec<String>, Vec<String>, Option<BTreeMap<String, String>>, Option<String>);

impl Inventories for Database {
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String> {
        self.read("inventories_of", |store| {
                let mut by_key: BTreeMap<String, StoredInventory> = BTreeMap::new();
                for row in store.query("inventory", Some(&eq("inventory", "source", source)), &[], None, None).map_err(Db::kit)? {
                    let key = text_of(&row, "key");
                    let Some((tests, ignored, needs_features, failure)) = decode_listed(&text_of(&row, "tests")) else { continue };
                    by_key.insert(key.clone(), StoredInventory { key, rows: Vec::new(), tests, ignored, needs_features, failure });
                }
                for row in
                    store.query("inventory_rows", Some(&eq("inventory_rows", "source", source)), &[], None, None).map_err(Db::kit)?
                {
                    if let Some(inventory) = by_key.get_mut(&text_of(&row, "key")) {
                        inventory.rows.push(Row::new(&text_of(&row, "kind"), text_of(&row, "name"), text_of(&row, "hash")));
                    }
                }
                let mut sets = SetCache::default();
                for (_, key, digest) in self.links_of(store, "inventory", source, None)? {
                    if let Some(inv) = by_key.get_mut(&key) {
                        if let Some(rows) = digest.map_or(Ok(None), |id| sets.rows(self, store, &id))? {
                            inv.rows = rows.to_vec();
                        } else {
                            by_key.remove(&key);
                        }
                    }
                }
                Ok(by_key.into_values().collect())
            })
            .map_err(|e| self.failure("inventories_of", e))
    }

    fn save_inventory_needing(
        &self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String],
        needs_features: Option<&BTreeMap<String, String>>,
    ) -> Result<(), String> {
        let listed = serde_json::to_string(&(tests, ignored, needs_features))
            .map_err(|e| self.failure("save_inventory_needing", e))?;
        self.save_listed("save_inventory_needing", source, key, rows, &listed)
    }

    fn save_failed_inventory(&self, source: &str, key: &str, rows: &[Row], failure: &str) -> Result<(), String> {
        let none: &[String] = &[];
        let listed = serde_json::to_string(&(none, none, None::<&BTreeMap<String, String>>, failure))
            .map_err(|e| self.failure("save_failed_inventory", e))?;
        self.save_listed("save_failed_inventory", source, key, rows, &listed)
    }
}

fn decode_listed(listed: &str) -> Option<Listed> {
    if let Ok((tests, ignored, needs_features)) = serde_json::from_str(listed) {
        return Some((tests, ignored, needs_features, None));
    }
    let (tests, ignored, needs_features, failure) = serde_json::from_str(listed).ok()?;
    Some((tests, ignored, needs_features, Some(failure)))
}
