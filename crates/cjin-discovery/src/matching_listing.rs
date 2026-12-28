use crate::matching_inventory;
use cjin_rows::Row;
use cjin_store::Store;

pub fn matching_listing(
    db: &dyn Store, source: &str, current: &dyn Fn(&Row) -> String,
) -> Result<Option<cjin_store::StoredInventory>, String> {
    Ok(matching_inventory(db, source, current)?.filter(|inventory| inventory.failure.is_none()))
}
