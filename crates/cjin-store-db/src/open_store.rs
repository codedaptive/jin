use super::{fill_row_hashes, open_error, schema::schema, store_path, upgrade, Database, VERSION};
use ccsrv_db::{Db, DbError, OpenMode};
use cjin_store::{Deadline, OpenError};
use std::path::Path;

pub fn open_store(state: &Path, repository_id: &str, mode: OpenMode) -> Result<Database, OpenError> {
    let path = store_path(state, repository_id);
    let (db, version) = match Db::open(&path, &schema(mode, VERSION), mode) {
        Err(DbError::Older { found: version @ 1..=super::ENV_DIGEST, .. }) if mode == OpenMode::ReadOnly => {
            (Db::open(&path, &schema(mode, version), mode).map_err(open_error)?, version)
        }
        Err(error @ DbError::Backend(_)) if mode == OpenMode::Write => {
            let read = OpenMode::ReadOnly;
            if let Err(DbError::Older { found: 12, .. }) = Db::open(&path, &schema(read, VERSION), read) {
                return Err(OpenError::Unreadable(format!("{} has unknown schema 12; no Jin writes it", path.display())));
            }
            return Err(open_error(error));
        }
        result => (result.map_err(open_error)?, VERSION),
    };
    if mode == OpenMode::Write {
        fill_row_hashes(&db).map_err(open_error)?;
        upgrade::index_inputs(&db).map_err(open_error)?;
        super::digest_env::digest_env(&db).map_err(open_error)?;
    }
    Ok(Database(db, version, Deadline::new(Deadline::DEFAULT), Default::default(), mode))
}
