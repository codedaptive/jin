use super::{fill_row_hashes, not_a_store::not_a_store, open_error, schema::schema, store_path, upgrade, Database, VERSION};
use ccsrv_db::persistence_kit::install_key_path_occupied;
use ccsrv_db::{Db, DbError, OpenMode};
use cjin_store::{Deadline, OpenError};
use std::io::Read;
use std::path::Path;

pub fn open_store(state: &Path, repository_id: &str, mode: OpenMode) -> Result<Database, OpenError> {
    let path = store_path(state, repository_id);
    let (db, version) = match Db::open(&path, &schema(mode, VERSION), mode) {
        Err(DbError::Older { found: version @ (1..=super::ENV_DIGEST | super::BUILD_TIME), .. }) if mode == OpenMode::ReadOnly => {
            (Db::open(&path, &schema(mode, version), mode).map_err(open_error)?, version)
        }
        Err(error @ DbError::Backend(_)) => return Err(backend_error(&path, mode, error)),
        result => (result.map_err(open_error)?, VERSION),
    };
    if mode == OpenMode::Write {
        fill_row_hashes(&db).map_err(open_error)?;
        upgrade::index_inputs(&db).map_err(open_error)?;
        super::digest_env::digest_env(&db).map_err(open_error)?;
    }
    Ok(Database(db, version, Deadline::new(Deadline::DEFAULT), Default::default(), mode))
}

fn backend_error(path: &Path, mode: OpenMode, error: DbError) -> OpenError {
    if header(path).is_some_and(|bytes| not_a_store(&bytes)) && !path.parent().is_some_and(install_key_path_occupied) {
        return OpenError::Unreadable(format!("{} is not a store Jin can read", path.display()));
    }
    let read = OpenMode::ReadOnly;
    if mode == OpenMode::Write
        && matches!(Db::open(path, &schema(read, VERSION), read), Err(DbError::Older { found: 12, .. }))
    {
        return OpenError::Unreadable(format!("{} has unknown schema 12; no Jin writes it", path.display()));
    }
    open_error(error)
}

fn header(path: &Path) -> Option<Vec<u8>> {
    if !std::fs::symlink_metadata(path).ok()?.file_type().is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path).ok()?.take(16).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}
