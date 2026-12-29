use super::{backend_error::backend_error, open_error::open_error, schema::schema, schema_versions::VERSION};
use ccsrv_db::{Db, DbError, OpenMode};
use cjin_store::OpenError;
use std::path::Path;

pub(crate) fn open_at(path: &Path, mode: OpenMode) -> Result<Db, OpenError> {
    Db::open(path, &schema(mode, VERSION), mode).map_err(|error| match error {
        DbError::Backend(_) => backend_error(path, error),
        _ => open_error(error),
    })
}
