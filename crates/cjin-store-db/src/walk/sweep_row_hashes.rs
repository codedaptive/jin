use super::Walk;
use crate::calls::unmet::Unmet;
use crate::pruning::exists::exists;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;

pub(super) fn sweep_row_hashes(
    store: &dyn RowStore, after: &[String], unread: &mut Vec<Unmet>,
) -> Result<Option<Vec<String>>, DbError> {
    Walk::sweep_keys(store, "row_hashes", ["kind", "name", "hash"], after, unread, |fields, _| {
        let [Some(kind), Some(name), Some(hash)] = fields else { return Ok(true) };
        Ok(!exists(store, "paths", &[("kind", kind), ("name", name), ("hash", hash)])?)
    })
}
