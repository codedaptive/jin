use super::input_owners::InputOwners;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_input, Unmet};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use std::collections::BTreeSet;

pub(super) fn unreadable_sets(store: &dyn RowStore, unread: &mut Vec<Unmet>) -> Result<BTreeSet<String>, DbError> {
    let sets = store.query_projected("input_sets", &["digest"], None, &[], None, None).map_err(Db::kit)?;
    let mut digests = Vec::with_capacity(sets.len());
    for set in &sets {
        match set.text_in("digest", "digest") {
            Ok(digest) => digests.push(digest),
            Err(reason) => {
                let raw = set.get("digest");
                let name = InputOwners::for_digest(store, raw)?;
                unread.push(unread_input("input_sets", vec![raw.cloned()], &name, &reason));
            }
        }
    }
    let usable = super::usable_sets::usable_sets(store, &digests)?;
    Ok(digests.into_iter().filter(|digest| !usable.contains(*digest)).map(str::to_owned).collect())
}

#[cfg(test)]
#[path = "unreadable_sets_tests.rs"]
mod tests;
