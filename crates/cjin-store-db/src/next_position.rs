use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore};
use ccsrv_db::{int_of, Db, DbError};

pub(super) fn next_position(store: &dyn RowStore) -> Result<usize, DbError> {
    let newest = [OrderClause::descending(Column::new("input_rows", "position"))];
    let found = store.query_projected("input_rows", &["position"], None, &newest, Some(1), None).map_err(Db::kit)?;
    Ok(found.first().map_or(0, |row| int_of(row, "position") as usize + 1))
}
