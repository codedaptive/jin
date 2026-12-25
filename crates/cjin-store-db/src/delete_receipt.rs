use super::delete_receipt_rows::delete_receipt_rows;
use super::predicates::all_eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(super) fn delete_receipt(store: &dyn RowStore, id: &str) -> Result<(), DbError> {
    delete_receipt_rows(store, id)?;
    store.delete("holds", &all_eq("holds", &[("what", "receipt"), ("id", id)])).map(|_| ()).map_err(Db::kit)
}
