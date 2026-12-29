use crate::calls::unmet::Unmet;
use crate::support::predicates::{keys, values};
use super::{open_error::open_error, recorded_first_commit::recorded_first_commit, unread_first_commit::unread_first_commit};
use ccsrv_db::Db;
use cjin_store::{check_first_commit, FirstCommit, OpenError};
use std::path::Path;

pub(super) fn adopt_first_commit(db: &Db, path: &Path, name: &str, first_commit: &str) -> Result<Vec<Unmet>, OpenError> {
    let recorded = db.write(|store| {
        let recorded = recorded_first_commit(store)?;
        let checked = check_first_commit(path, name, first_commit, &recorded);
        if let Ok(Some(id)) = &checked {
            let row = values(&[("first_commit", id.as_str())], &[("slot", 0)]);
            store.upsert("store_identity", row, &keys(&["slot"])).map_err(Db::kit)?;
        }
        Ok(checked.map(|_| recorded))
    }).map_err(open_error)??;
    Ok(match recorded {
        FirstCommit::Unreadable(reason) => vec![unread_first_commit(&reason)],
        FirstCommit::None | FirstCommit::Id(_) => Vec::new(),
    })
}

#[cfg(test)]
#[path = "adopt_first_commit_tests.rs"]
mod tests;
