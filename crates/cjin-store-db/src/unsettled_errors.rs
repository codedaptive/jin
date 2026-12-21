use super::predicates::eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(super) fn unsettled_errors(store: &dyn RowStore) -> Result<bool, DbError> {
    let errors = eq("observations", "outcome", "error");
    Ok(!store.query_projected("observations", &["id"], Some(&errors), &[], Some(1), None)
        .map_err(Db::kit)?.is_empty())
}

#[cfg(test)]
#[path = "unsettled_errors_tests.rs"]
mod tests;
