use super::newest_readable::newest_readable;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::Unmet;
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate};
use ccsrv_db::DbError;

pub(super) fn next_sequence(
    store: &dyn RowStore, table: &str, which: Option<&StoragePredicate>, unread: &mut Vec<Unmet>,
) -> Result<i64, DbError> {
    let newest = newest_readable(store, table, which, unread)?;
    Ok(newest.and_then(|row| row.int_in("sequence", "sequence").ok()).map_or(1, |last| last + 1))
}

#[cfg(test)]
#[path = "next_sequence_tests.rs"]
mod tests;
