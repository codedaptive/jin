use super::open_calls::open_calls;
use super::predicates::all_eq;
use super::release_call::release_call;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{text_of, Db, DbError};
use std::collections::BTreeSet;

pub(crate) fn open_holders(store: &dyn RowStore, cutoff: &str) -> Result<BTreeSet<String>, DbError> {
    let stale = StoragePredicate::And(vec![
        all_eq("holds", &[("holder", "call"), ("what", "written")]),
        StoragePredicate::Lt(Column::new("holds", "id"), TypedValue::Text(cutoff.into())),
    ]);
    for row in store.query("holds", Some(&stale), &[], None, None).map_err(Db::kit)? {
        release_call(store, &text_of(&row, "name"))?;
    }
    open_calls(store, cutoff)
}
