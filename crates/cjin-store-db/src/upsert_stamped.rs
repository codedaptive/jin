use super::predicates::Values;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate};
use ccsrv_db::{Db, DbError};

pub(super) fn upsert_stamped(
    store: &dyn RowStore, table: &str, values: Values, keys: &[String], stamp: &str,
) -> Result<bool, DbError> {
    let columns: Vec<&str> = values.keys().map(String::as_str).filter(|column| *column != stamp).collect();
    let which = StoragePredicate::And(
        values.iter().filter(|(column, _)| keys.contains(column))
            .map(|(column, value)| StoragePredicate::Eq(Column::new(table, column), value.clone())).collect(),
    );
    let stored = store.query_projected(table, &columns, Some(&which), &[], Some(1), None).map_err(Db::kit)?;
    if stored.first().is_some_and(|row| columns.iter().all(|column| row.get(column) == values.get(*column))) {
        return Ok(false);
    }
    store.upsert(table, values, keys).map_err(Db::kit)?;
    Ok(true)
}

#[cfg(test)]
#[path = "upsert_stamped_tests.rs"]
mod tests;
