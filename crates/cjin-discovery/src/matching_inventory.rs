use crate::kept_listings::parse;
use crate::newest_failed_inventory;
use cjin_diff::diff_rows;
use cjin_rows::Row;
use cjin_store::{Store, StoredInventory, LISTING_NOTE_KIND};

pub fn matching_inventory(
    db: &dyn Store, source: &str, current: &dyn Fn(&Row) -> String,
) -> Result<Option<StoredInventory>, String> {
    let (failed, passed): (Vec<_>, Vec<_>) = db.inventories_of(source)?.into_iter()
        .filter(|inv| !inv.rows.is_empty()).partition(|inv| inv.failure.is_some());
    let mut notes = Vec::new();
    if failed.len() > 1 {
        notes.extend(db.findings()?.into_iter().filter(|(kind, _)| kind == LISTING_NOTE_KIND)
            .filter_map(|(_, message)| parse(&message)).filter(|note| !note.why.is_empty()));
    }
    Ok(newest_failed_inventory(failed, &notes, source, current)
        .or_else(|| passed.into_iter().find(|inv| diff_rows(&inv.rows, current).is_empty())))
}
