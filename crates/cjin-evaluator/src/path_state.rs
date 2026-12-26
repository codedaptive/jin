use cjin_rows::{blob_id, special_kind, ABSENT, DIRECTORY, UNREADABLE};
use std::path::Path;

pub(super) fn path_state(path: &Path) -> String {
    let meta = match std::fs::metadata(path) {
        Ok(meta) => meta,
        Err(e) => return super::error_state::error_state(&e),
    };
    if meta.is_dir() {
        return DIRECTORY.to_string();
    }
    file_state(path, &meta, blob_id)
}

pub(super) fn file_state(path: &Path, meta: &std::fs::Metadata, hash: fn(&[u8]) -> String) -> String {
    let mut state = if special_kind(meta) {
        unreadable(meta)
    } else {
        match std::fs::read(path) {
            Ok(bytes) => hash(&bytes),
            Err(e) if super::error_state::error_state(&e) == ABSENT => return ABSENT.to_string(),
            Err(_) => unreadable(meta),
        }
    };
    if is_executable(meta) {
        state.push_str("+x");
    }
    state
}

fn unreadable(meta: &std::fs::Metadata) -> String {
    let modified = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
    let modified = modified.map_or_else(String::new, |d| format!("{}.{:09}", d.as_secs(), d.subsec_nanos()));
    format!("{UNREADABLE}{}:{modified}", meta.len())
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
