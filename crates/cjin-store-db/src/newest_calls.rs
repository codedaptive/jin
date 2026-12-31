use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StorageRow};
use ccsrv_db::{Db, DbError};
use cjin_store::KEPT_CALLS;

pub(super) fn newest_calls(store: &dyn RowStore) -> Result<Vec<StorageRow>, DbError> {
    let order = [OrderClause::descending(Column::new("calls", "id"))];
    store.query("calls", None, &order, Some(KEPT_CALLS), None).map_err(Db::kit)
}
