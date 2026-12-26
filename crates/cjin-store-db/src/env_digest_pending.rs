use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, Db, DbError};

pub(super) fn env_digest_pending(store: &dyn RowStore) -> Result<Option<i64>, DbError> {
    let rows = store.query("env_digest_pending", None, &[], Some(1), None).map_err(Db::kit)?;
    Ok(rows.first().map(|row| int_of(row, "slot")))
}

#[cfg(test)]
#[path = "env_digest_pending_tests.rs"]
mod tests;
