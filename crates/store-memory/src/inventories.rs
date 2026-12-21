use super::Memory;
use std::collections::BTreeMap;
use cjin_rows::Row;
use cjin_store::{Inventories, StoredInventory};

impl Inventories for Memory {
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String> {
        self.access("inventories_of", true, |state| {
            let mut listings = Vec::new();
            for (key, inv) in state.inventories.range((source.to_owned(), String::new())..)
                .take_while(|((name, _), _)| name == source)
            {
                state.call_listings.insert(key.clone());
                listings.push(inv.clone());
            }
            Ok(listings)
        })
    }
    fn save_inventory_needing(&self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String],
        needs_features: Option<&BTreeMap<String, String>>) -> Result<(), String> {
        self.access("save_inventory_needing", false, |state| {
            let inv = StoredInventory {
                key: key.into(), rows: rows.to_vec(), tests: tests.to_vec(), ignored: ignored.to_vec(),
                needs_features: needs_features.cloned(),
            };
            let listing = (source.into(), key.into());
            state.seq += 1;
            state.listing_order.insert(listing.clone(), state.seq);
            state.call_listings.insert(listing.clone());
            state.inventories.insert(listing, inv);
            Ok(())
        })
    }
}
