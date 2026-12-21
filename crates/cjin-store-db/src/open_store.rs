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
    let ready = if mode == OpenMode::Write {
        fill_row_hashes(&db).map_err(open_error)?;
        upgrade::index_inputs(&db).map_err(open_error)?;
        super::settle_pass::settle_pass(&db, Some(Deadline::DEFAULT)).map_err(open_error)?
    } else {
        db.read(|store| {
            Ok((version >= super::CALLS && super::settled::settled(store)?)
                || !super::unsettled_errors::unsettled_errors(store)?)
        }).map_err(open_error)?
    };
    Ok(Database(db, version, Deadline::new(Deadline::DEFAULT), Default::default(), ready.into(), Default::default()))
}
