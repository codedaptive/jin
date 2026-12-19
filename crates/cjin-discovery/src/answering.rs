use crate::failure_of::failure_of;
use crate::reads_hold::reads_hold;
use cjin_rows::Row;
use cjin_store::{Store, StoredInventory};

pub(crate) fn answering(
    db: &dyn Store,
    source: &str,
    current: &dyn Fn(&Row) -> String,
    tracked: &dyn Fn(&str) -> bool,
    failed: bool,
) -> Result<Option<StoredInventory>, String> {
    let mut found: Vec<StoredInventory> = db.inventories_of(source)?.into_iter()
        .filter(|inv| reads_hold(inv, current, tracked))
        .filter(|inv| failed || failure_of(inv).is_none())
        .collect();
    found.sort_by_key(|inv| failure_of(inv).is_some());
    Ok(found.into_iter().next())
}
