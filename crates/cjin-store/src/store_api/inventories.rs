use crate::StoredInventory;
use cjin_rows::Row;
use std::collections::BTreeMap;

pub trait Inventories {
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String>;
    fn save_inventory_needing(
        &self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String],
        needs_features: Option<&BTreeMap<String, String>>,
        test_files: &[(String, String)],
    ) -> Result<(), String>;
    fn save_failed_inventory(
        &self, source: &str, key: &str, rows: &[Row], failure: &str,
    ) -> Result<(), String>;
}
