use ccsrv_db::persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage, Storage};
use ccsrv_db::DbError;
use std::path::Path;

pub(super) fn vacuum(path: &Path) -> Result<(), DbError> {
    let backend = BackendConfiguration::Sqlite {
        path: path.to_str().ok_or_else(|| DbError::Backend(format!("not UTF-8: {}", path.display())))?.to_string(),
        busy_timeout_secs: 30.0,
    };
    let storage = SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), backend))
        .map_err(|e| DbError::Backend(e.to_string()))?;
    storage.perform_maintenance(None, None).map_err(|e| DbError::Backend(e.to_string()))?;
    Ok(())
}
