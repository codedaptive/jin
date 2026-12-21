use super::{inputs::among_ints, SETTLED};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(super) fn settled(store: &dyn RowStore) -> Result<bool, DbError> {
    Ok(store.count("call_ids", Some(&among_ints("call_ids", "slot", &[SETTLED]))).map_err(Db::kit)? != 0)
}
