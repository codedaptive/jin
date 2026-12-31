use crate::observed::cleared;
use crate::support::predicates::eq;
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use ccsrv_db::{Db, DbError};

pub(super) fn live_row(store: &dyn RowStore, id: &str) -> Result<Option<StorageRow>, DbError> {
    let which = eq("observations", "id", id);
    let rows = store.query("observations", Some(&which), &[], None, None).map_err(Db::kit)?;
    Ok(rows.into_iter().next().filter(|row| !cleared(row)))
}
