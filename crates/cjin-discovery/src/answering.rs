use crate::failure_of::failure_of;
use cjin_diff::diff_rows;
use cjin_rows::Row;
use cjin_store::{Store, StoredInventory};

pub(crate) fn answering(db: &dyn Store, source: &str, current: &dyn Fn(&Row) -> String, failed: bool) -> Result<Option<StoredInventory>, String> {
    let mut answers: Vec<StoredInventory> = db.inventories_of(source)?.into_iter()
        .filter(|inv| !inv.rows.is_empty() && diff_rows(&inv.rows, current).is_empty())
        .filter(|inv| failed || failure_of(inv).is_none())
        .collect();
    answers.sort_by_key(|inv| failure_of(inv).is_some());
    Ok(answers.into_iter().next())
}
