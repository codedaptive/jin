use crate::{notes_for, KeptListing};
use cjin_diff::diff_rows;
use cjin_rows::Row;
use cjin_store::StoredInventory;

pub fn newest_failed_inventory(
    inventories: Vec<StoredInventory>, notes: &[KeptListing], source: &str, current: &dyn Fn(&Row) -> String,
) -> Option<StoredInventory> {
    inventories.into_iter().filter(|inv| inv.failure.is_some() && !inv.rows.is_empty())
        .filter(|inv| diff_rows(&inv.rows, current).is_empty())
        .min_by_key(|inv| notes_for(notes, source).position(|note| note.key.as_ref() == Some(&inv.key)).unwrap_or(usize::MAX))
}
