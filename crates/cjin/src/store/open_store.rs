//! Opening the repository's database.

use super::{schema, store_path};
use ccsrv_db::{Db, OpenMode};

/// The database of repository `repository_id`, opened for writing (created when missing) or read-only (never
/// created). Err is the message for exit 4.
pub fn open_store(repository_id: &str, mode: OpenMode) -> Result<Db, String> {
    let path = store_path(repository_id)?;
    Db::open(&path, &schema(), mode).map_err(|e| e.to_string())
}
