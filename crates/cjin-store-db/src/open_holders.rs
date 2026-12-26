use super::open_calls::open_calls;
use super::predicates::all_eq;
use super::release_call::release_call;
use super::unread_hold::unread_hold;
use super::unmet::Unmet;
use ccsrv_db::persistence_kit::{RowStore, TypedValue::Text};
use ccsrv_db::{text_of, Db, DbError};
use std::collections::BTreeSet;

pub(crate) fn open_holders(
    store: &dyn RowStore, cutoff: &str, unread: &mut Vec<Unmet>,
) -> Result<BTreeSet<String>, DbError> {
    let which = all_eq("holds", &[("holder", "call"), ("what", "written")]);
    let written = store.query("holds", Some(&which), &[], None, None).map_err(Db::kit)?;
    for row in &written {
        if !matches!(row.get("id"), Some(Text(time)) if time.as_str() < cutoff) {
            continue;
        }
        if !matches!(row.get("name"), Some(Text(_))) {
            unread.push(unread_hold(row, "its call cannot be read"));
        }
        release_call(store, &text_of(row, "name"))?;
    }
    let open = open_calls(store, cutoff, unread)?;
    for row in &written {
        if matches!(row.get("id"), Some(Text(_))) {
            continue;
        }
        unread.push(unread_hold(row, "its time cannot be read"));
        let name = text_of(row, "name");
        if !open.contains(&name) {
            release_call(store, &name)?;
        }
    }
    Ok(open)
}
