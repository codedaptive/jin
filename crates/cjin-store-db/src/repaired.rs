use super::inputs::among_ints;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(super) const MARKED: i64 = 1;

pub(super) fn repaired(store: &dyn RowStore) -> Result<bool, DbError> {
    Ok(store.count("call_ids", Some(&among_ints("call_ids", "slot", &[MARKED]))).map_err(Db::kit)? != 0)
}
