use crate::support::predicates::values;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{Db, DbError};

pub(super) fn sweep_builds(store: &dyn RowStore, (now, cutoff): &(String, String)) -> Result<Option<Vec<String>>, DbError> {
    let time = Column::new("crate_builds", "time");
    let undated = StoragePredicate::IsNull(time.clone());
    store.update("crate_builds", values(&[("time", now)], &[]), &undated).map_err(Db::kit)?;
    let expired = StoragePredicate::Lt(time, TypedValue::Text(cutoff.clone()));
    store.delete("crate_builds", &expired).map_err(Db::kit)?;
    Ok(None)
}
