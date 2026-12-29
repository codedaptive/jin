use super::{backend_error::backend_error, open_error::open_error, recorded_first_commit::recorded_first_commit, schema::schema, schema_versions::{FIRST_COMMIT, VERSION}, unread_first_commit_id::UNREAD_FIRST_COMMIT_ID};
use ccsrv_db::{Db, DbError, OpenMode};
use cjin_store::{check_first_commit, OpenError};
use std::path::Path;

pub(super) fn probe_first_commit(path: &Path, name: &str, first_commit: &str) -> Result<(), OpenError> {
    if name == first_commit {
        return Ok(());
    }
    let read = OpenMode::ReadOnly;
    let recorded_at = |version| Db::open(path, &schema(read, version), read).and_then(|db| db.read(recorded_first_commit));
    let answer = match recorded_at(VERSION) {
        Err(DbError::Older { found, .. } | DbError::Newer { found, .. }) if found >= FIRST_COMMIT => recorded_at(found),
        answer => answer,
    };
    match answer {
        Ok(recorded) => {
            let known = recorded.as_ref().map(|id| id.as_deref().unwrap_or(UNREAD_FIRST_COMMIT_ID));
            check_first_commit(path, name, first_commit, known).map(|_| ())
        }
        Err(DbError::Missing(_) | DbError::Older { .. }) => Ok(()),
        Err(error @ DbError::Backend(_)) => Err(backend_error(path, error)),
        Err(error) => Err(open_error(error)),
    }
}
