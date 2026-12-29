use crate::line::holds_table;
use super::backend_error::backend_error;
use super::open_error::open_error;
use super::schema_versions::VERSION;
use ccsrv_db::persistence_kit::SchemaDeclaration;
use ccsrv_db::{Db, DbError, OpenMode};
use cjin_store::OpenError;
use std::path::Path;

pub(super) fn probe(path: &Path) -> Result<Option<i32>, OpenError> {
    if !holds_table(path)? {
        return Ok(None);
    }
    match Db::open(path, &SchemaDeclaration::new("ccjin", VERSION, Vec::new()), OpenMode::ReadOnly) {
        Ok(_) => Ok(Some(VERSION)),
        Err(DbError::Missing(_)) => Ok(None),
        Err(DbError::Older { found, .. }) => Ok(Some(found)),
        Err(error @ DbError::Backend(_)) => Err(backend_error(path, error)),
        Err(error) => Err(open_error(error)),
    }
}
