use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::Unmet;
use crate::calls::unread_receipt::unread_receipt;
use crate::support::chunk::CHUNK;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, StorageRow};
use ccsrv_db::{Db, DbError};

pub(super) fn newest_readable(
    store: &dyn RowStore, table: &str, which: Option<&StoragePredicate>, unread: &mut Vec<Unmet>,
) -> Result<Option<StorageRow>, DbError> {
    let order = [OrderClause::descending(Column::new(table, "sequence"))];
    let (mut offset, mut limit) = (0, 1);
    loop {
        let rows = store.query(table, which, &order, Some(limit), Some(offset)).map_err(Db::kit)?;
        let last_page = rows.len() < limit;
        for row in rows {
            match row.int_in("sequence", "sequence") {
                Ok(_) => return Ok(Some(row)),
                Err(reason) => unread.push(unread_receipt(&row, "id", &reason)),
            }
        }
        if last_page {
            return Ok(None);
        }
        offset += limit;
        limit = CHUNK;
    }
}
