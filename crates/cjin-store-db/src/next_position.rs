use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore};
use ccsrv_db::{int_of, Db, DbError};

pub(super) fn next_position(store: &dyn RowStore) -> Result<usize, DbError> {
    let mut highest = -1;
    for table in ["input_rows", "input_members"] {
        let newest = [OrderClause::descending(Column::new(table, "position"))];
        let found = store.query_projected(table, &["position"], None, &newest, Some(1), None).map_err(Db::kit)?;
        if let Some(row) = found.first() {
            highest = highest.max(int_of(row, "position"));
        }
    }
    highest.checked_add(1).and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| DbError::Backend("input position out of range".into()))
}
