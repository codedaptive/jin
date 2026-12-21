use super::UnusableStore;
use cjin_rows::Row;
use cjin_store::{Inventories, StoredInventory, Unusable};
use std::collections::BTreeMap;

impl Inventories for UnusableStore {
    fn inventories_of(&self, _: &str) -> Result<Vec<StoredInventory>, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn save_inventory(&self, _: &str, _: &str, _: &[Row], _: &[String], _: &[String]) -> Result<(), String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn save_inventory_needing(&self, _: &str, _: &str, _: &[Row], _: &[String], _: &[String],
        _: Option<&BTreeMap<String, String>>) -> Result<(), String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }
}
