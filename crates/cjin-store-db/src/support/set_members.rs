use super::members_of::members_of;
use super::predicates::eq;
use crate::calls::readable_call::TypedRow;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(crate) fn set_members(store: &dyn RowStore, digest: &str) -> Result<Option<Vec<usize>>, DbError> {
    let found = store.query_projected("input_sets", &["members"], Some(&eq("input_sets", "digest", digest)), &[], Some(1), None)
        .map_err(Db::kit)?;
    Ok(found.first().and_then(|row| row.text_in("members", "members").ok())
        .and_then(|text| members_of(digest, text)))
}

#[cfg(test)]
#[path = "set_members_tests.rs"]
mod tests;
