use super::hold_row::hold_row;
use super::listing_id::listing_id;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;

pub(super) fn hold_items(
    store: &dyn RowStore, holder: &str, name: &str,
    results: &[String], receipts: &[String], listings: &[(String, String)],
) -> Result<(), DbError> {
    for id in results {
        hold_row(store, holder, name, "result", id)?;
    }
    for id in receipts {
        hold_row(store, holder, name, "receipt", id)?;
    }
    for (source, key) in listings {
        hold_row(store, holder, name, "listing", &listing_id(source, key)?)?;
    }
    Ok(())
}
