use crate::calls::readable_call::TypedRow;
use crate::support::among_ints::among_ints;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use cjin_store::FirstCommit;

pub(super) fn recorded_first_commit(store: &dyn RowStore) -> Result<FirstCommit, DbError> {
    let slot = among_ints("store_identity", "slot", &[0]);
    let rows = store.query("store_identity", Some(&slot), &[], Some(1), None).map_err(Db::kit)?;
    Ok(match rows.first().map(|row| row.text_in("first_commit", "first commit")) {
        None => FirstCommit::None,
        Some(Ok(id)) => FirstCommit::Id(id.into()),
        Some(Err(reason)) => FirstCommit::Unreadable(reason),
    })
}

#[cfg(test)]
#[path = "recorded_first_commit_tests.rs"]
mod tests;
