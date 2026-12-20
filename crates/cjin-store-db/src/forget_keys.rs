use super::predicates::{all_eq, values};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(super) fn forget_keys(store: &dyn RowStore, test: &str, keys: &[String]) -> Result<usize, DbError> {
    let mut count = 0;
    for key in keys {
        let which = all_eq("observations", &[("test", test), ("key", key)]);
        count += store.update("observations", values(&[], &[("forgotten", 1)]), &which).map_err(Db::kit)?;
    }
    Ok(count)
}
