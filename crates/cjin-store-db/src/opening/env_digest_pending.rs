use crate::calls::readable_call::TypedRow;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(super) fn env_digest_pending(store: &dyn RowStore) -> Result<Option<Result<i64, String>>, DbError> {
    let rows = store.query("env_digest_pending", None, &[], Some(1), None).map_err(Db::kit)?;
    Ok(rows.first().map(|row| row.int_in("slot", "step")))
}

#[cfg(test)]
#[path = "env_digest_pending_tests.rs"]
mod tests;
