use super::Walk;
use crate::support::predicates::all_eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(super) fn sweep_row_hashes(store: &dyn RowStore, after: &[String]) -> Result<Option<Vec<String>>, DbError> {
    Walk::sweep_keys(store, "row_hashes", ["kind", "name", "hash"], after, |[kind, name, hash]| {
        let path = all_eq("paths", &[("kind", kind), ("name", name), ("hash", hash)]);
        Ok(store.query("paths", Some(&path), &[], Some(1), None).map_err(Db::kit)?.is_empty())
    })
}
