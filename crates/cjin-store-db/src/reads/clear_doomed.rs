use super::delete_receipt_rows::delete_receipt_rows;
use crate::support::predicates::all_eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(super) fn clear_doomed(store: &dyn RowStore, id: &str) -> Result<(), DbError> {
    let marker = all_eq("holds", &[("holder", "doomed"), ("name", ""), ("what", "receipt"), ("id", id)]);
    if store.delete("holds", &marker).map_err(Db::kit)? > 0 {
        delete_receipt_rows(store, id)?;
    }
    Ok(())
}
