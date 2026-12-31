use super::MissingStore;
use cjin_rows::Row;
use cjin_store::{Inventories, StoredInventory};

impl Inventories for MissingStore<'_> {
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String> {
        Ok(self.read(|s| s.inventories_of(source)))
    }

    fn save_inventory_needing(&self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String],
        needs_features: Option<&std::collections::BTreeMap<String, String>>) -> Result<(), String> {
        self.write((), |s| s.save_inventory_needing(source, key, rows, tests, ignored, needs_features))
    }
}
