use super::predicates::*;
use super::Database;
use ccsrv_db::text_of;
use ccsrv_db::Db;
use cjin_rows::Row;
use cjin_store::*;
use super::set_cache::SetCache;
use std::collections::BTreeMap;
impl Inventories for Database {
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String> {
        let listings: Vec<StoredInventory> = self.read("inventories_of", |store| {
                let mut by_key: BTreeMap<String, StoredInventory> = BTreeMap::new();
                for row in store.query("inventory", Some(&eq("inventory", "source", source)), &[], None, None).map_err(Db::kit)? {
                    let key = text_of(&row, "key");
                    let raw = text_of(&row, "tests");
                    let (tests, ignored, needs_features) = serde_json::from_str(&raw)
                        .map(|(tests, ignored)| (tests, ignored, None))
                        .or_else(|_| serde_json::from_str(&raw).map(|(tests, ignored, map)| (tests, ignored, Some(map))))
                        .map_err(|_| super::DbError::Backend(format!("invalid inventory tests for source {source}, key {key}")))?;
                    by_key.insert(key.clone(), StoredInventory { key, rows: Vec::new(), tests, ignored, needs_features });
                }
                for row in
                    store.query("inventory_rows", Some(&eq("inventory_rows", "source", source)), &[], None, None).map_err(Db::kit)?
                {
                    if let Some(inventory) = by_key.get_mut(&text_of(&row, "key")) {
                        inventory.rows.push(Row::new(&text_of(&row, "kind"), text_of(&row, "name"), text_of(&row, "hash")));
                    }
                }
                let mut sets = SetCache::new(self.1 >= super::INDEXED);
                for (_, key, digest) in self.links_of(store, "inventory", source, None)? {
                    if let Some(inv) = by_key.get_mut(&key) {
                        if let Some(rows) = sets.rows(store, &digest)? {
                            inv.rows = rows.to_vec();
                        } else {
                            by_key.remove(&key);
                        }
                    }
                }
                Ok(by_key.into_values().collect())
            })
            .map_err(|e| self.failure("inventories_of", e))?;
        self.5.lock().map_err(|e| self.failure("inventories_of", e))?
            .extend(listings.iter().map(|inv| super::listing_id::listing_id(source, &inv.key)));
        Ok(listings)
    }

    fn save_inventory_needing(&self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String],
        needs_features: Option<&BTreeMap<String, String>>) -> Result<(), String> {
        self.marked()?;
        let listed = match needs_features {
            None => serde_json::to_string(&(tests, ignored)),
            Some(map) => serde_json::to_string(&(tests, ignored, map)),
        }.map_err(|e| self.failure("save_inventory_needing", e))?;
        let identity = keys(&["source", "key"]);
        self.publish("save_inventory_needing", || rows.to_vec(), |inputs| {
            inputs.link("inventory", source, key, rows)?;
            Ok(values(&[("source", source), ("key", key), ("tests", &listed)], &[("time", now_ms())]))
        }, |store, inventory, replaced| {
            store.upsert("inventory", inventory, &identity).map_err(Db::kit)?;
            super::sweep_sets::sweep_sets(store, replaced.iter().cloned().collect())
        }).map_err(|e| self.failure("save_inventory_needing", e))?;
        self.5.lock().map_err(|e| self.failure("save_inventory_needing", e))?
            .insert(super::listing_id::listing_id(source, key));
        Ok(())
    }
}
