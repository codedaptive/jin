use super::{backend_error::backend_error, open_error, recorded_first_commit::recorded_first_commit, schema::schema, VERSION};
use ccsrv_db::{Db, DbError, OpenMode};
use cjin_store::{check_first_commit, OpenError};
use std::path::Path;

pub(super) fn probe_first_commit(path: &Path, name: &str, first_commit: &str) -> Result<(), OpenError> {
    if name == first_commit {
        return Ok(());
    }
    let read = OpenMode::ReadOnly;
    match Db::open(path, &schema(read, VERSION), read).and_then(|db| db.read(recorded_first_commit)) {
        Ok(recorded) => check_first_commit(path, name, first_commit, recorded.as_deref()).map(|_| ()),
        Err(DbError::Missing(_) | DbError::Older { .. } | DbError::Newer { .. }) => Ok(()),
        Err(error @ DbError::Backend(_)) => Err(backend_error(path, error)),
        Err(error) => Err(open_error(error)),
    }
}
