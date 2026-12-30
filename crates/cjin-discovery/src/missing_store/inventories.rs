use super::MissingStore;
use cjin_rows::Row;
use cjin_store::{Inventories, StoredInventory};
use std::collections::BTreeMap;
use std::sync::PoisonError;

impl Inventories for MissingStore<'_> {
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String> {
        Ok(self.read(|s| s.inventories_of(source)))
    }

    fn save_inventory_needing(&self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String], needs_features: Option<&BTreeMap<String, String>>, test_files: &[(String, String)]) -> Result<(), String> {
        if self.write(false, |s| s.save_inventory_needing(source, key, rows, tests, ignored, needs_features, test_files).map(|()| true))? {
            self.saved.lock().unwrap_or_else(PoisonError::into_inner).push(source.to_string());
        }
        Ok(())
    }

    fn save_failed_inventory(&self, source: &str, key: &str, rows: &[Row], failure: &str) -> Result<(), String> {
        self.write((), |s| s.save_failed_inventory(source, key, rows, failure))
    }
}
