use super::predicates::all_eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{text_of, Db, DbError};
use std::collections::BTreeSet;

pub(super) fn doomed_receipts(store: &dyn RowStore) -> Result<BTreeSet<String>, DbError> {
    let which = all_eq("holds", &[("holder", "doomed"), ("name", ""), ("what", "receipt")]);
    Ok(store.query("holds", Some(&which), &[], None, None).map_err(Db::kit)?.iter().map(|row| text_of(row, "id")).collect())
}
