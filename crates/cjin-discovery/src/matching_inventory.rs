use cjin_diff::diff_rows;
use cjin_rows::Row;
use cjin_store::Store;

pub fn matching_inventory(
    db: &dyn Store, source: &str, current: &dyn Fn(&Row) -> String,
) -> Result<Option<cjin_store::StoredInventory>, String> {
    Ok(db.inventories_of(source)?.into_iter()
        .filter(|inv| !inv.rows.is_empty() && diff_rows(&inv.rows, current).is_empty())
        .min_by_key(|inv| inv.failure.is_none()))
}
