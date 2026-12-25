use super::predicates::*;
use super::upsert_stamped::upsert_stamped;
use super::Database;
use ccsrv_db::persistence_kit::TypedValue;
use ccsrv_db::{int_of, text_of, Db};
use cjin_rows::Row;
use cjin_store::*;
use super::set_cache::SetCache;
use std::collections::BTreeMap;
impl Inventories for Database {
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String> {
        self.read("inventories_of", |store| {
                let mut by_key: BTreeMap<String, StoredInventory> = BTreeMap::new();
                for row in store.query("inventory", Some(&eq("inventory", "source", source)), &[], None, None).map_err(Db::kit)? {
                    let key = text_of(&row, "key");
                    let Ok((tests, ignored, needs_features)) = serde_json::from_str(&text_of(&row, "tests")) else { continue };
                    by_key.insert(key.clone(), StoredInventory { key, rows: Vec::new(), tests, ignored, needs_features });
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
                        if let Some(rows) = sets.rows(store, &digest)? {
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
        self.refuse_read_only("save_inventory_needing")?;
        self.marked()?;
        let listed = serde_json::to_string(&(tests, ignored, needs_features))
            .map_err(|e| self.failure("save_inventory_needing", e))?;
        let identity = keys(&["source", "key"]);
        self.publish("save_inventory_needing", || rows.to_vec(), |inputs| {
            inputs.link("inventory", source, key, rows)?;
            Ok(values(&[("source", source), ("key", key), ("tests", &listed)], &[]))
        }, |store, mut inventory, replaced| {
            let which = eq("inventory", "source", source);
            let last = store.query_projected("inventory", &["time"], Some(&which), &[], None, None)
                .map_err(Db::kit)?.iter().map(|row| int_of(row, "time")).max();
            let now = now_ms();
            let time = last.map_or(now, |last| now.max(last + 1));
            inventory.insert("time".into(), TypedValue::Int(time));
            let wrote = if replaced.is_empty() {
                upsert_stamped(store, "inventory", inventory, &identity, "time")?
            } else {
                store.upsert("inventory", inventory, &identity).map_err(Db::kit)?;
                true
            };
            if wrote {
                store.delete("inventory_rows", &all_eq("inventory_rows", &[("source", source), ("key", key)])).map_err(Db::kit)?;
            }
            super::sweep_sets::sweep_sets(store, replaced.iter().cloned().collect())?;
            Ok(Held { listings: vec![(source.into(), key.into())], ..Held::default() })
        }).map_err(|e| self.failure("save_inventory_needing", e))
    }
}
