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
        needs_features: Option<&BTreeMap<String, String>>,
    ) -> Result<(), String> {
        self.access_holding("save_inventory_needing", |state, _| {
            let inv = StoredInventory {
                key: key.into(), rows: rows.to_vec(), tests: tests.to_vec(), ignored: ignored.to_vec(),
                needs_features: needs_features.cloned(),
            };
            let listing = (source.into(), key.into());
            if state.inventories.get(&listing).map(|(_, saved)| saved) != Some(&inv) {
                state.seq += 1;
                state.inventories.insert(listing.clone(), (state.seq, inv));
            }
            Ok(((), Held { listings: vec![listing], ..Held::default() }))
        })
    }
}

#[cfg(test)]
#[path = "inventories_tests.rs"]
mod tests;
