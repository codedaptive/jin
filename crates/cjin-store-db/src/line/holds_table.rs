use crate::opening::backend_error::backend_error;
use crate::opening::open_error::open_error;
use ccsrv_db::persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage, Storage};
use ccsrv_db::{is_local_disk, DbError};
use cjin_store::OpenError;
use std::path::Path;

const BUSY_TIMEOUT_SECS: f64 = 30.0;

pub(crate) fn holds_table(store: &Path) -> Result<bool, OpenError> {
    if !store.is_file() {
        return Ok(false);
    }
    if let Some(Err(file_system)) = store.parent().map(is_local_disk) {
        return Err(open_error(DbError::NotLocal { path: store.into(), file_system }));
    }
    let path = store.to_str().ok_or_else(|| OpenError::Unreadable(format!("not UTF-8: {}", store.display())))?.to_string();
    let backend = BackendConfiguration::Sqlite { path, busy_timeout_secs: BUSY_TIMEOUT_SECS };
    SqliteStorage::admit(EstateConfiguration::new(RowKey::nil(), backend))
        .and_then(|admitted| admitted.map_or(Ok(false), |storage| storage.has_no_tables().map(|none| !none)))
        .map_err(|error| backend_error(store, DbError::Backend(error.to_string())))
}
