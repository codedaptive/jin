use super::damaged_calls::damaged_calls;
use super::predicates::all_eq;
use super::unread_hold::unread_hold;
use super::unmet::Unmet;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{Db, DbError};
use std::collections::BTreeSet;

pub(super) fn open_calls(
    store: &dyn RowStore, cutoff: &str, unread: &mut Vec<Unmet>,
) -> Result<BTreeSet<String>, DbError> {
    let which = StoragePredicate::And(vec![
        all_eq("holds", &[("holder", "call"), ("what", "written")]),
        StoragePredicate::Gte(Column::new("holds", "id"), TypedValue::Text(cutoff.into())),
    ]);
    let damaged = damaged_calls(store, unread)?;
    let mut open = BTreeSet::new();
    for row in store.query("holds", Some(&which), &[], None, None).map_err(Db::kit)? {
        match (row.get("id"), row.get("name")) {
            (Some(TypedValue::Text(_)), Some(TypedValue::Text(name))) => {
                if !damaged.contains(name) {
                    open.insert(name.clone());
                }
            }
            (Some(TypedValue::Text(_)), _) => unread.push(unread_hold(&row, "its call cannot be read")),
            _ => unread.push(unread_hold(&row, "its time cannot be read")),
        }
    }
    Ok(open)
}
