use super::open_calls::open_calls;
use crate::support::predicates::all_eq;
use super::readable_call::TypedRow;
use super::release_call::release_call;
use super::unread_hold::unread_hold;
use super::unmet::Unmet;
use ccsrv_db::persistence_kit::{RowStore, StorageRow, TypedValue::Text};
use ccsrv_db::{Db, DbError};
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
        let Some(name) = written_name(row, unread) else { continue };
        release_call(store, name)?;
    }
    let open = open_calls(store, cutoff, unread)?;
    for row in &written {
        if matches!(row.get("id"), Some(Text(_))) {
            continue;
        }
        unread.push(unread_hold(row, "its time cannot be read"));
        let Some(name) = written_name(row, unread) else { continue };
        if !open.contains(name) {
            release_call(store, name)?;
        }
    }
    Ok(open)
}

fn written_name<'a>(row: &'a StorageRow, unread: &mut Vec<Unmet>) -> Option<&'a str> {
    match row.text_in("name", "call") {
        Ok(name) => Some(name),
        Err(_) => {
            unread.push(unread_hold(row, "its call cannot be read"));
            None
        }
    }
}
