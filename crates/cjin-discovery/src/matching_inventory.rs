use crate::answers;
use cjin_rows::Row;
use cjin_store::{Store, StoredInventory};

pub fn matching_inventory(
    db: &dyn Store,
    source: &str,
    current: &dyn Fn(&Row) -> String,
    tracked: &dyn Fn(&str) -> bool,
) -> Result<Option<StoredInventory>, String> {
    Ok(db.inventories_of(source)?.into_iter().find(|inv| answers(inv, current, tracked)))
}
