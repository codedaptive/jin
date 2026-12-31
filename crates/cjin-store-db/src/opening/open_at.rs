use super::{backend_error::backend_error, schema::schema, schema_versions::VERSION};
use ccsrv_db::{Db, OpenMode};
use cjin_store::OpenError;
use std::path::Path;

pub(crate) fn open_at(path: &Path, mode: OpenMode) -> Result<Db, OpenError> {
    Db::open(path, &schema(mode, VERSION), mode, &crate::db_options()?).map_err(|error| backend_error(path, error))
}
