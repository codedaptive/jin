use crate::calls::unmet::Unmet;
use crate::support::predicates::{keys, values};
use super::{open_error::open_error, recorded_first_commit::recorded_first_commit, unread_first_commit::unread_first_commit, unread_first_commit_id::UNREAD_FIRST_COMMIT_ID};
use ccsrv_db::Db;
use cjin_store::{check_first_commit, OpenError};
use std::path::Path;

pub(super) fn adopt_first_commit(db: &Db, path: &Path, name: &str, first_commit: &str) -> Result<Vec<Unmet>, OpenError> {
    let unread = db.write(|store| {
        let recorded = recorded_first_commit(store)?;
        let known = recorded.as_ref().map(|id| id.as_deref().unwrap_or(UNREAD_FIRST_COMMIT_ID));
        let checked = check_first_commit(path, name, first_commit, known);
        if let Ok(Some(id)) = &checked {
            let row = values(&[("first_commit", id.as_str())], &[("slot", 0)]);
            store.upsert("store_identity", row, &keys(&["slot"])).map_err(Db::kit)?;
        }
        Ok(checked.map(|_| recorded.and_then(Result::err)))
    }).map_err(open_error)??;
    Ok(unread.iter().map(|reason| unread_first_commit(reason)).collect())
}

#[cfg(test)]
#[path = "adopt_first_commit_tests.rs"]
mod tests;
