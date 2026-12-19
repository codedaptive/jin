use crate::answering::answering;
use cjin_rows::Row;
use cjin_store::{Store, StoredInventory};

pub fn matching_inventory(
    db: &dyn Store,
    source: &str,
    current: &dyn Fn(&Row) -> String,
    tracked: &dyn Fn(&str) -> bool,
) -> Result<Option<StoredInventory>, String> {
    answering(db, source, current, tracked, false)
}
