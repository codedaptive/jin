use crate::support::predicates::eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(super) fn delete_receipt_rows(store: &dyn RowStore, id: &str) -> Result<(), DbError> {
    for (table, column) in [
        ("receipts", "id"), ("receipt_states", "id"), ("receipt_tests", "receipt"),
        ("receipt_children", "receipt"), ("receipt_caller_env", "receipt"),
    ] {
        store.delete(table, &eq(table, column, id)).map_err(Db::kit)?;
    }
    Ok(())
}
