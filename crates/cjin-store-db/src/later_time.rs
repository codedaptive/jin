use ccsrv_db::persistence_kit::{RowStore, StoragePredicate};
use ccsrv_db::{int_of, Db, DbError};
use cjin_store::now_ms;

pub(super) fn later_time(store: &dyn RowStore, table: &str, which: Option<&StoragePredicate>) -> Result<i64, DbError> {
    let last = store.query_projected(table, &["time"], which, &[], None, None)
        .map_err(Db::kit)?.iter().map(|row| int_of(row, "time")).max();
    let now = now_ms();
    Ok(last.map_or(now, |last| now.max(last + 1)))
}

#[cfg(test)]
#[path = "later_time_tests.rs"]
mod tests;
