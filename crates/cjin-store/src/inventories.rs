use crate::StoredInventory;
use cjin_rows::Row;
use std::collections::BTreeMap;

pub trait Inventories {
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String>;
    fn save_inventory(&self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String]) -> Result<(), String> {
        self.save_inventory_needing(source, key, rows, tests, ignored, None)
    }
    fn save_inventory_needing(&self, _source: &str, _key: &str, _rows: &[Row], _tests: &[String], _ignored: &[String],
        _needs_features: Option<&BTreeMap<String, String>>) -> Result<(), String> {
        Err("save_inventory_needing is not forwarded by this store".into())
    }
}
