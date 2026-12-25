use super::inputs::among_ints;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{text_of, Db, DbError};

pub(super) fn recorded_first_commit(store: &dyn RowStore) -> Result<Option<String>, DbError> {
    let slot = among_ints("store_identity", "slot", &[0]);
    let rows = store.query("store_identity", Some(&slot), &[], Some(1), None).map_err(Db::kit)?;
    Ok(rows.first().map(|row| text_of(row, "first_commit")))
}
