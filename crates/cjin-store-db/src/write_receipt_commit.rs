use super::predicates::{all_eq, values};
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore};
use ccsrv_db::{int_of, Db, DbError};

pub(super) fn write_receipt_commit(
    store: &dyn RowStore, id: &str, node: &str, level: &str, commit: &str,
) -> Result<(), DbError> {
    let table = "receipt_commits";
    let which = all_eq(table, &[("receipt", id), ("commit_id", commit)]);
    if !store.query(table, Some(&which), &[], Some(1), None).map_err(Db::kit)?.is_empty() {
        return Ok(());
    }
    let order = [OrderClause::descending(Column::new(table, "sequence"))];
    let last = store.query(table, None, &order, Some(1), None).map_err(Db::kit)?;
    let sequence = last.first().map_or(1, |row| int_of(row, "sequence") + 1);
    let row = values(&[("receipt", id), ("commit_id", commit), ("node", node), ("level", level)], &[("sequence", sequence)]);
    store.insert(table, row).map_err(Db::kit)?;
    Ok(())
}
