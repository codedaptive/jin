use super::predicates::all_eq;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{Db, DbError};

pub(super) fn call_fresh(store: &dyn RowStore, id: i64, cutoff: &str) -> Result<bool, DbError> {
    let which = StoragePredicate::And(vec![
        all_eq("holds", &[("holder", "call"), ("name", &id.to_string()), ("what", "written")]),
        StoragePredicate::Gte(Column::new("holds", "id"), TypedValue::Text(cutoff.into())),
    ]);
    Ok(!store.query("holds", Some(&which), &[], Some(1), None).map_err(Db::kit)?.is_empty())
}
