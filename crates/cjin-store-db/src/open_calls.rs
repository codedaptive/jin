use super::predicates::all_eq;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{text_of, Db, DbError};
use std::collections::BTreeSet;

pub(super) fn open_calls(store: &dyn RowStore, cutoff: &str) -> Result<BTreeSet<String>, DbError> {
    let which = StoragePredicate::And(vec![
        all_eq("holds", &[("holder", "call"), ("what", "written")]),
        StoragePredicate::Gte(Column::new("holds", "id"), TypedValue::Text(cutoff.into())),
    ]);
    Ok(store.query("holds", Some(&which), &[], None, None).map_err(Db::kit)?.iter().map(|row| text_of(row, "name")).collect())
}
