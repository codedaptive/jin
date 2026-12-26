use super::damaged_calls::damaged_calls;
use super::predicates::all_eq;
use super::unread_hold::unread_hold;
use super::unmet::Unmet;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{Db, DbError};

pub(super) fn call_fresh(
    store: &dyn RowStore, id: i64, cutoff: &str, unread: &mut Vec<Unmet>,
) -> Result<bool, DbError> {
    let name = id.to_string();
    if damaged_calls(store, unread)?.contains(&name) {
        return Ok(false);
    }
    let which = StoragePredicate::And(vec![
        all_eq("holds", &[("holder", "call"), ("name", &name), ("what", "written")]),
        StoragePredicate::Gte(Column::new("holds", "id"), TypedValue::Text(cutoff.into())),
    ]);
    let mut fresh = false;
    for row in store.query("holds", Some(&which), &[], None, None).map_err(Db::kit)? {
        if matches!(row.get("id"), Some(TypedValue::Text(_))) {
            fresh = true;
        } else {
            unread.push(unread_hold(&row, "its time cannot be read"));
        }
    }
    Ok(fresh)
}
