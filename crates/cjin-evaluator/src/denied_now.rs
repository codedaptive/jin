use cjin_rows::{LIST, STAT, UNREADABLE};
use std::path::Path;

pub(super) fn denied_now(kind: &str, path: &Path) -> bool {
    let error = match kind {
        LIST => std::fs::read_dir(path).err(),
        STAT => std::fs::metadata(path).err(),
        _ if path.is_dir() => None,
        _ => std::fs::File::open(path).err(),
    };
    error.is_some_and(|e| super::error_state::error_state(&e) == UNREADABLE)
}
