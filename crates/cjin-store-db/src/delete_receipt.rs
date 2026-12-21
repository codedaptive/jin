use super::predicates::eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(super) fn delete_receipt(store: &dyn RowStore, id: &str) -> Result<(), DbError> {
    store.delete("receipts", &eq("receipts", "id", id)).map_err(Db::kit)?;
    store.delete("receipt_states", &eq("receipt_states", "id", id)).map_err(Db::kit)?;
    store.delete("receipt_tests", &eq("receipt_tests", "receipt", id)).map_err(Db::kit)?;
    store.delete("receipt_children", &eq("receipt_children", "receipt", id)).map_err(Db::kit)?;
    store.delete("receipt_caller_env", &eq("receipt_caller_env", "receipt", id)).map_err(Db::kit)?;
    store.delete("receipt_commits", &eq("receipt_commits", "receipt", id)).map_err(Db::kit)?;
    let which = super::predicates::all_eq("holds", &[("what", "receipt"), ("id", id)]);
    store.delete("holds", &which).map_err(Db::kit)?;
    Ok(())
}
