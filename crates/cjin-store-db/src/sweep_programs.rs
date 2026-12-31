use super::predicates::eq;
use super::prune_step::Walk;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(super) fn sweep_programs(store: &dyn RowStore, after: &[String]) -> Result<Option<Vec<String>>, DbError> {
    Walk::sweep_keys(store, "test_programs", ["test", "program"], after, |[test, _]| {
        let registered = eq("registrations", "test", test);
        Ok(store.query("registrations", Some(&registered), &[], Some(1), None).map_err(Db::kit)?.is_empty())
    })
}
