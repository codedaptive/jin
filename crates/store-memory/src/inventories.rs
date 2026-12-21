use super::Memory;
use std::collections::BTreeMap;
use cjin_rows::Row;
use cjin_store::{Inventories, StoredInventory};

impl Inventories for Memory {
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String> {
        self.access("inventories_of", true, |state| Ok(state.inventories.iter().filter(|((s, _), _)| s == source).map(|(_, inv)| inv.clone()).collect()))
    }
    fn save_inventory_needing(&self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String],
        needs_features: Option<&BTreeMap<String, String>>) -> Result<(), String> {
        self.access("save_inventory_needing", false, |state| {
            let inv = StoredInventory {
                key: key.into(), rows: rows.to_vec(), tests: tests.to_vec(), ignored: ignored.to_vec(),
                needs_features: needs_features.cloned(),
            };
            state.inventories.insert((source.into(), key.into()), inv);
            Ok(())
        })
    }
}
