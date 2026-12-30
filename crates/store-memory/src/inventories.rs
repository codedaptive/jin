use super::Memory;
use cjin_rows::Row;
use cjin_store::{Held, Inventories, StoredInventory};
use std::collections::BTreeMap;

impl Inventories for Memory {
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String> {
        self.access("inventories_of", true, |state| Ok(state.inventories.iter().filter(|((s, _), _)| s == source).map(|(_, (_, inv))| inv.clone()).collect()))
    }
    fn save_inventory_needing(
        &self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String],
        needs_features: Option<&BTreeMap<String, String>>, test_files: &[(String, String)],
    ) -> Result<(), String> {
        insert_inventory(self, "save_inventory_needing", source, StoredInventory {
            key: key.into(), rows: rows.to_vec(), tests: tests.to_vec(), ignored: ignored.to_vec(),
            needs_features: needs_features.cloned(), failure: None, test_files: test_files.to_vec(),
        })
    }
    fn save_failed_inventory(
        &self, source: &str, key: &str, rows: &[Row], failure: &str,
    ) -> Result<(), String> {
        insert_inventory(self, "save_failed_inventory", source, StoredInventory {
            key: key.into(), rows: rows.to_vec(), tests: vec![], ignored: vec![],
            needs_features: None, failure: Some(failure.into()), test_files: vec![],
        })
    }
}

fn insert_inventory(store: &Memory, call: &str, source: &str, inv: StoredInventory) -> Result<(), String> {
    store.access_holding(call, |state, _, _| {
        let listing = (source.into(), inv.key.clone());
        state.seq += 1;
        state.inventories.insert(listing.clone(), (state.seq, inv));
        Ok(((), Held { listings: vec![listing], ..Held::default() }, true))
    })
}

#[cfg(test)]
#[path = "inventories_tests.rs"]
mod tests;
