use super::damaged_calls::damaged_calls;
use crate::support::predicates::all_eq;
use super::unread_hold::unread_hold;
use super::unmet::Unmet;
use ccsrv_db::persistence_kit::{RowStore, TypedValue};
use ccsrv_db::{Db, DbError};
use std::collections::BTreeSet;

pub(crate) fn open_calls(
    store: &dyn RowStore, cutoff: &str, unread: &mut Vec<Unmet>,
) -> Result<BTreeSet<String>, DbError> {
    let which = all_eq("holds", &[("holder", "call"), ("what", "written")]);
    let damaged = damaged_calls(store, unread)?;
    let mut open = BTreeSet::new();
    for row in store.query("holds", Some(&which), &[], None, None).map_err(Db::kit)? {
        match (row.get("id"), row.get("name")) {
            (Some(TypedValue::Text(time)), _) if time.as_str() < cutoff => {}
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
