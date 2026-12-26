use super::damaged_calls::damaged_calls;
use super::predicates::all_eq;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{Db, DbError};
use std::collections::BTreeSet;

pub(super) fn open_calls(store: &dyn RowStore, cutoff: &str) -> Result<BTreeSet<String>, DbError> {
    let which = StoragePredicate::And(vec![
        all_eq("holds", &[("holder", "call"), ("what", "written")]),
        StoragePredicate::Gte(Column::new("holds", "id"), TypedValue::Text(cutoff.into())),
    ]);
    let damaged = damaged_calls(store)?;
    Ok(store.query("holds", Some(&which), &[], None, None).map_err(Db::kit)?.iter().filter_map(|row| {
        match (row.get("id"), row.get("name")) {
            (Some(TypedValue::Text(_)), Some(TypedValue::Text(name))) if !damaged.contains(name) => Some(name.clone()),
            _ => None,
        }
    }).collect())
}
