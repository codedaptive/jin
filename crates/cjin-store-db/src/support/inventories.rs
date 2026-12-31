use super::inventory_files::inventory_files;
use super::owner_words::owner_words;
use super::predicates::eq;
use super::set_cache::SetCache;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, Unmet, LISTED_AGAIN};
use crate::Database;
use ccsrv_db::persistence_kit::{RowStore, StorageRow, TypedValue::Text};
use ccsrv_db::{Db, DbError};
use cjin_rows::Row;
use cjin_store::{Inventories, StoredInventory};
use std::collections::BTreeMap;

impl Inventories for Database {
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String> {
        self.read("inventories_of", |store| {
                let (mut by_key, unread) = stored_listings(store, source)?;
                if !unread.is_empty() { self.meet(unread); }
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
        needs_features: Option<&BTreeMap<String, String>>, test_files: &[(String, String)],
    ) -> Result<(), String> {
        let listed = serde_json::to_string(&(tests, ignored, needs_features))
            .map_err(|e| self.failure("save_inventory_needing", e))?;
        self.save_listed("save_inventory_needing", source, key, rows, &listed, test_files)
    }

    fn save_failed_inventory(&self, source: &str, key: &str, rows: &[Row], failure: &str) -> Result<(), String> {
        let none: &[String] = &[];
        let listed = serde_json::to_string(&(none, none, None::<&BTreeMap<String, String>>, failure))
            .map_err(|e| self.failure("save_failed_inventory", e))?;
        self.save_listed("save_failed_inventory", source, key, rows, &listed, &[])
    }
}

pub(super) fn stored_listings(
    store: &dyn RowStore, source: &str,
) -> Result<(BTreeMap<String, StoredInventory>, Vec<Unmet>), DbError> {
    let selected = |table: &str| {
        store.query(table, Some(&eq(table, "source", source)), &[], None, None).map_err(Db::kit)
    };
    let (mut kept, mut unread) = listings(source, selected("inventory")?, selected("inventory_rows")?);
    for (key, files) in inventory_files(store, source, &mut unread)? {
        match files {
            Ok(files) => {
                if let Some(inv) = kept.get_mut(&key).filter(|inv| inv.failure.is_none()) {
                    inv.test_files = files;
                }
            }
            Err(reason) => {
                kept.remove(&key);
                let identity = vec![Some(Text(source.into())), Some(Text(key))];
                unread.push(unread_stored("inventory", identity, &owner_words("inventory", source), LISTED_AGAIN, &reason));
            }
        }
    }
    Ok((kept, unread))
}

fn listings(
    source: &str, inventory: Vec<StorageRow>, rows: Vec<StorageRow>,
) -> (BTreeMap<String, StoredInventory>, Vec<Unmet>) {
    let mut by_key = BTreeMap::new();
    let mut unread = Vec::new();
    let mut missing = |key: Option<&str>, reason: &str| {
        let identity = vec![Some(Text(source.into())), key.map(|k| Text(k.into()))];
        unread.push(unread_stored("inventory", identity, &owner_words("inventory", source), LISTED_AGAIN, reason));
    };
    for row in inventory {
        let key = match row.text_in("key", "key") {
            Ok(key) => key,
            Err(reason) => {
                missing(None, &reason);
                continue;
            }
        };
        let listed = row.text_in("tests", "tests").and_then(|text| {
            decode_listed(text).ok_or_else(|| "its tests cannot be decoded".to_owned())
        });
        match listed {
            Ok((tests, ignored, needs_features, failure)) => {
                by_key.insert(key.to_owned(), StoredInventory {
                    key: key.into(), rows: Vec::new(), tests, ignored, needs_features, failure, test_files: vec![],
                });
            }
            Err(reason) => missing(Some(key), &reason),
        }
    }
    for row in rows {
        let Ok(key) = row.text_in("key", "key") else {
            missing(None, "a row of it has no readable key");
            by_key.clear();
            continue;
        };
        let [Ok(kind), Ok(name), Ok(hash)] = ["kind", "name", "hash"].map(|c| row.text_in(c, c)) else {
            missing(Some(key), "a row of it cannot be read");
            by_key.remove(key);
            continue;
        };
        if let Some(listing) = by_key.get_mut(key) {
            listing.rows.push(Row::new(kind, name, hash));
        }
    }
    (by_key, unread)
}

type Listed = (Vec<String>, Vec<String>, Option<BTreeMap<String, String>>, Option<String>);

fn decode_listed(listed: &str) -> Option<Listed> {
    if let Ok((tests, ignored, needs_features)) = serde_json::from_str(listed) {
        return Some((tests, ignored, needs_features, None));
    }
    let (tests, ignored, needs_features, failure) = serde_json::from_str(listed).ok()?;
    Some((tests, ignored, needs_features, Some(failure)))
}

#[cfg(test)]
#[path = "inventories_tests.rs"]
mod tests;
