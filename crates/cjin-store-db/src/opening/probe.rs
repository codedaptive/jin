use crate::line::holds_table;
use super::backend_error::backend_error;
use super::schema_versions::VERSION;
use ccsrv_db::persistence_kit::SchemaDeclaration;
use ccsrv_db::{Db, DbError, OpenMode};
use cjin_store::OpenError;
use std::path::Path;

pub(super) fn probe(path: &Path) -> Result<Option<i32>, OpenError> {
    if !holds_table(path)? {
        return Ok(None);
    }
    let options = crate::db_options()?;
    let check_layout = |version| {
        Db::open(path, &SchemaDeclaration::new("ccjin", version, Vec::new()), OpenMode::ReadOnly, &options)
    };
    let answer = check_layout(VERSION);
    if let Err(DbError::Older { found, .. } | DbError::Newer { found, .. }) = &answer {
        if let Err(upgrade @ OpenError::UpgradeRequired(_)) = check_layout(*found).map_err(|e| backend_error(path, e)) {
            return Err(upgrade);
        }
    }
    match answer {
        Ok(_) => Ok(Some(VERSION)),
        Err(DbError::Missing(_)) => Ok(None),
        Err(DbError::Older { found, .. }) => Ok(Some(found)),
        Err(error) => Err(backend_error(path, error)),
    }
}
