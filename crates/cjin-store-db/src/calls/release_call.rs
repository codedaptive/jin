use crate::support::predicates::all_eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(super) fn release_call(store: &dyn RowStore, name: &str) -> Result<(), DbError> {
    store.delete("holds", &all_eq("holds", &[("holder", "call"), ("name", name)])).map(|_| ()).map_err(Db::kit)
}
