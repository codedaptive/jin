use super::predicates::{keys, values};
use super::{open_error, recorded_first_commit::recorded_first_commit};
use ccsrv_db::Db;
use cjin_store::{check_first_commit, OpenError};
use std::path::Path;

pub(super) fn adopt_first_commit(db: &Db, path: &Path, name: &str, first_commit: &str) -> Result<(), OpenError> {
    let checked = db.write(|store| {
        let checked = check_first_commit(path, name, first_commit, recorded_first_commit(store)?.as_deref());
        if let Ok(Some(id)) = &checked {
            let row = values(&[("first_commit", id.as_str())], &[("slot", 0)]);
            store.upsert("store_identity", row, &keys(&["slot"])).map_err(Db::kit)?;
        }
        Ok(checked)
    }).map_err(open_error)?;
    checked.map(|_| ())
}

#[cfg(test)]
#[path = "adopt_first_commit_tests.rs"]
mod tests;
