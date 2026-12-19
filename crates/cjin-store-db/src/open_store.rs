use super::{fill_row_hashes, open_error, schema::schema, store_path, upgrade, Database, VERSION};
use ccsrv_db::{Db, DbError, OpenMode};
use cjin_store::{Deadline, OpenError};
use std::path::Path;

pub fn open_store(state: &Path, repository_id: &str, mode: OpenMode) -> Result<Database, OpenError> {
    let path = store_path(state, repository_id);
    let (db, version) = match Db::open(&path, &schema(mode, VERSION), mode) {
        Err(DbError::Older { found: version @ 1..VERSION, .. }) if mode == OpenMode::ReadOnly => {
            (Db::open(&path, &schema(mode, version), mode).map_err(open_error)?, version)
        }
        result => (result.map_err(open_error)?, VERSION),
    };
    if mode == OpenMode::Write {
        fill_row_hashes(&db).map_err(open_error)?;
        upgrade::index_inputs(&db).map_err(open_error)?;
    }
    let database = Database(db, version, Deadline::new(Deadline::DEFAULT), Default::default());
    if mode == OpenMode::Write {
        database.catch_up(state, repository_id);
    }
    Ok(database)
}
