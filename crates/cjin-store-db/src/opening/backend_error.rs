use super::{not_a_store::not_a_store, open_error::open_error};
use ccsrv_db::persistence_kit::{install_key_path_occupied, StorageError, STORAGE_LAYOUT_VERSION};
use ccsrv_db::DbError;
use cjin_store::OpenError;
use std::io::Read;
use std::path::Path;

pub(crate) fn backend_error(path: &Path, error: DbError) -> OpenError {
    let DbError::Backend(why) = &error else { return open_error(error) };
    let layout = StorageError::StorageLayoutRequiresMigration { stored_version: 0, current_version: STORAGE_LAYOUT_VERSION };
    if *why == layout.to_string() {
        return match std::path::absolute(path) {
            Ok(path) => OpenError::UpgradeRequired(path),
            Err(e) => OpenError::Unreadable(format!("{}: {e}", path.display())),
        };
    }
    if header(path).is_some_and(|bytes| not_a_store(&bytes)) && !path.parent().is_some_and(install_key_path_occupied) {
        return OpenError::Unreadable(format!("{} is not a store Jin can read", path.display()));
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
