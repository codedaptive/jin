use crate::calls::readable_call::TypedRow;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore};
use ccsrv_db::{Db, DbError};

pub(super) fn next_position(store: &dyn RowStore) -> Result<usize, DbError> {
    let mut highest = -1;
    for table in ["input_rows", "input_members"] {
        let newest = [OrderClause::descending(Column::new(table, "position"))];
        for offset in 0.. {
            let found = store.query_projected(table, &["position"], None, &newest, Some(1), Some(offset)).map_err(Db::kit)?;
            let Some(row) = found.first() else { break };
            if let Ok(position) = row.int_in("position", "position") {
                highest = highest.max(position);
                break;
            }
        }
    }
    highest.checked_add(1).and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| DbError::Backend("input position out of range".into()))
}

#[cfg(test)]
#[path = "next_position_tests.rs"]
mod tests;
