use cjin_rows::{special_path, LIST, STAT, UNREADABLE};
use read_regular::PathRead;
use std::path::Path;

pub(super) fn denied_now(kind: &str, path: &Path) -> bool {
    if special_path(path) {
        return true;
    }
    let error = match kind {
        LIST => std::fs::read_dir(path).err(),
        STAT => std::fs::metadata(path).err(),
        _ if path.is_dir() => None,
        _ => return matches!(read_regular::read_regular(path), PathRead::Special | PathRead::Unreadable),
    };
    error.is_some_and(|e| super::error_state::error_state(&e) == UNREADABLE)
}

#[cfg(all(test, unix))]
#[path = "denied_now_tests.rs"]
mod denied_now_tests;
