use super::damaged_calls::damaged_calls;
use super::predicates::all_eq;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{Db, DbError};

pub(super) fn call_fresh(store: &dyn RowStore, id: i64, cutoff: &str) -> Result<bool, DbError> {
    let name = id.to_string();
    if damaged_calls(store)?.contains(&name) {
        return Ok(false);
    }
    let which = StoragePredicate::And(vec![
        all_eq("holds", &[("holder", "call"), ("name", &name), ("what", "written")]),
        StoragePredicate::Gte(Column::new("holds", "id"), TypedValue::Text(cutoff.into())),
    ]);
    let written = store.query("holds", Some(&which), &[], None, None).map_err(Db::kit)?;
    Ok(written.iter().any(|row| matches!(row.get("id"), Some(TypedValue::Text(_)))))
}
