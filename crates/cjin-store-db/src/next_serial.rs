use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore};
use ccsrv_db::{int_of, Db, DbError};

pub(super) fn next_serial(store: &dyn RowStore, tables: &[&str]) -> Result<i64, DbError> {
    let mut last = 0;
    for &table in tables {
        let order = [OrderClause::descending(Column::new(table, "serial"))];
        let rows = store.query_projected(table, &["serial"], None, &order, Some(1), None).map_err(Db::kit)?;
        last = rows.first().map_or(last, |row| last.max(int_of(row, "serial")));
    }
    Ok(last + 1)
}

#[cfg(test)]
#[path = "next_serial_tests.rs"]
mod tests;
