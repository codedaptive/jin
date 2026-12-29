use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StorageRow};
use ccsrv_db::{Db, DbError};

pub(super) fn newest_calls(store: &dyn RowStore) -> Result<Vec<StorageRow>, DbError> {
    let order = ["started_ms", "pid", "id"].map(|column| OrderClause::descending(Column::new("calls", column)));
    store.query("calls", None, &order, None, None).map_err(Db::kit)
}
