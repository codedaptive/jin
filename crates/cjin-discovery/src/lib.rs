mod discover_all;
#[cfg(test)]
mod discover_all_tests;
mod missing_store;
mod refused;

pub use discover_all::discover_all;
pub use missing_store::MissingStore;
pub use refused::Refused;

use cjin_diff::diff_rows;
use cjin_rows::Row;
use cjin_store::Store;

pub fn matching_inventory(
    db: &dyn Store,
    source: &str,
    current: &dyn Fn(&Row) -> String,
) -> Result<Option<cjin_store::StoredInventory>, String> {
    Ok(db.inventories_of(source)?.into_iter().find(|inv| !inv.rows.is_empty() && diff_rows(&inv.rows, current).is_empty()))
}
