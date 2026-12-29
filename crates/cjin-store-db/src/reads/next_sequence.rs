use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::Unmet;
use crate::calls::unread_receipt::unread_receipt;
use crate::support::chunk::CHUNK;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate};
use ccsrv_db::{Db, DbError};

pub(super) fn next_sequence(
    store: &dyn RowStore, table: &str, which: Option<&StoragePredicate>, unread: &mut Vec<Unmet>,
) -> Result<i64, DbError> {
    let columns: &[&str] = match table {
        "receipts" => &["id", "node", "level", "code", "sequence"],
        _ => &["id", "node", "level", "sequence"],
    };
    let order = [OrderClause::descending(Column::new(table, "sequence"))];
    let (mut offset, mut limit) = (0, 1);
    loop {
        let rows = store.query_projected(table, columns, which, &order, Some(limit), Some(offset)).map_err(Db::kit)?;
        for row in &rows {
            match row.int_in("sequence", "sequence") {
                Ok(last) => return Ok(last + 1),
                Err(reason) => unread.push(unread_receipt(row, "id", &reason)),
            }
        }
        if rows.len() < limit {
            return Ok(1);
        }
        offset += limit;
        limit = CHUNK;
    }
}

#[cfg(test)]
#[path = "next_sequence_tests.rs"]
mod tests;
