use cjin_rows::{blob_id, ABSENT, DIRECTORY, UNREADABLE};
use read_regular::PathRead;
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
    let (mut state, executable) = match read_regular::read_regular(path) {
        PathRead::Bytes { bytes, executable } => (hash(&bytes), executable),
        PathRead::Absent => return ABSENT.to_string(),
        _ => (unreadable(meta), is_executable(meta)),
    };
    if executable {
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

#[cfg(all(test, unix))]
#[path = "path_state_tests.rs"]
mod path_state_tests;
