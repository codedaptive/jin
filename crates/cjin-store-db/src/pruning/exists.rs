use crate::support::predicates::all_eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(crate) fn exists(store: &dyn RowStore, table: &str, pairs: &[(&str, &str)]) -> Result<bool, DbError> {
    Ok(!store.query(table, Some(&all_eq(table, pairs)), &[], Some(1), None).map_err(Db::kit)?.is_empty())
}
