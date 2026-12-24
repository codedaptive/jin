use super::{backend_error::backend_error, open_error, schema::schema, VERSION};
use ccsrv_db::{Db, DbError, OpenMode};
use cjin_store::OpenError;
use std::path::Path;

pub(super) fn open_at(path: &Path, found: Option<i32>, mode: OpenMode) -> Result<(Db, i32), OpenError> {
    let version = match (mode, found) {
        (OpenMode::ReadOnly, Some(found)) => found,
        _ => VERSION,
    };
    match Db::open(path, &schema(mode, version), mode) {
        Ok(db) => Ok((db, version)),
        Err(error @ DbError::Backend(_)) => Err(backend_error(path, error)),
        Err(error) => Err(open_error(error)),
    }
}
