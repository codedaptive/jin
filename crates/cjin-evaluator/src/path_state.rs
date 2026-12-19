use super::unreadable::unreadable;
use cjin_rows::{blob_id, ABSENT, DIRECTORY};
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn path_state(path: &Path) -> String {
    let meta = match std::fs::metadata(path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == ErrorKind::PermissionDenied => return unreadable(),
        Err(_) => return ABSENT.to_string(),
    };
    if meta.is_dir() {
        return DIRECTORY.to_string();
    }
    file_state(path, &meta, blob_id)
}

fn file_state(path: &Path, meta: &std::fs::Metadata, hash: fn(&[u8]) -> String) -> String {
    let mut state = match std::fs::read(path) {
        Ok(bytes) => hash(&bytes),
        Err(e) if e.kind() == ErrorKind::NotFound => return ABSENT.to_string(),
        Err(_) => return unreadable(),
    };
    if is_executable(meta) {
        state.push_str("+x");
    }
    state
}

#[cfg(unix)]
fn is_executable(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn is_executable(_meta: &std::fs::Metadata) -> bool {
    false
}
