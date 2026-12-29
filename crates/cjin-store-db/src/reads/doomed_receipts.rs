use crate::support::predicates::all_eq;
use crate::calls::readable_call::TypedRow;
use crate::calls::unread_hold::unread_hold;
use crate::calls::unmet::Unmet;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use std::collections::BTreeSet;

pub(crate) fn doomed_receipts(store: &dyn RowStore) -> Result<(BTreeSet<String>, Vec<Unmet>), DbError> {
    let which = all_eq("holds", &[("holder", "doomed"), ("name", ""), ("what", "receipt")]);
    let mut ids = BTreeSet::new();
    let mut unread = Vec::new();
    for row in store.query("holds", Some(&which), &[], None, None).map_err(Db::kit)? {
        match row.text_in("id", "id") {
            Ok(id) => { ids.insert(id.to_owned()); }
            Err(_) => unread.push(unread_hold(&row, "its id cannot be read")),
        }
    }
    Ok((ids, unread))
}

#[cfg(test)]
#[path = "doomed_receipts_tests.rs"]
pub(super) mod tests;
