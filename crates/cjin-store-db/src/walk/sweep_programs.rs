use super::Walk;
use crate::calls::unmet::Unmet;
use crate::pruning::exists::exists;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;

pub(super) fn sweep_programs(
    store: &dyn RowStore, after: &[String], unread: &mut Vec<Unmet>,
) -> Result<Option<Vec<String>>, DbError> {
    Walk::sweep_keys(store, "test_programs", ["test", "program"], after, unread, |fields, _| {
        let [Some(test), Some(_)] = fields else { return Ok(false) };
        Ok(!exists(store, "registrations", &[("test", test)])?)
    })
}
