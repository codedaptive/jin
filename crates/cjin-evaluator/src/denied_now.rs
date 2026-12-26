use cjin_rows::{special_kind, LIST, STAT, UNREADABLE};
use std::path::Path;

pub(super) fn denied_now(kind: &str, path: &Path) -> bool {
    let error = match kind {
        LIST => std::fs::read_dir(path).err(),
        STAT => std::fs::metadata(path).err(),
        _ if path.is_dir() => None,
        _ => match std::fs::metadata(path) {
            Ok(meta) if special_kind(&meta) => return true,
            Ok(_) => std::fs::File::open(path).err(),
            Err(e) => Some(e),
        },
    };
    error.is_some_and(|e| super::error_state::error_state(&e) == UNREADABLE)
}

#[cfg(all(test, unix))]
#[path = "denied_now_tests.rs"]
mod denied_now_tests;
