use cjin_rows::{blob_id, ABSENT, DIRECTORY, UNREADABLE};
use read_regular::PathRead;
use std::path::Path;

pub(super) fn path_state(path: &Path) -> String {
    file_state(path, blob_id)
}

pub(super) fn file_state(path: &Path, hash: fn(&[u8]) -> String) -> String {
    match read_regular::read_regular(path) {
        PathRead::Bytes { bytes, executable } => with_mode(hash(&bytes), executable),
        PathRead::Directory => DIRECTORY.to_string(),
        PathRead::Absent => ABSENT.to_string(),
        PathRead::Special | PathRead::Unreadable => match std::fs::metadata(path) {
            Ok(meta) => with_mode(unreadable(&meta), read_regular::is_executable(&meta)),
            Err(e) => super::error_state::error_state(&e),
        },
    }
}

fn with_mode(mut state: String, executable: bool) -> String {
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

#[cfg(all(test, unix))]
#[path = "path_state_tests.rs"]
mod path_state_tests;
