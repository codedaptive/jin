use cjin_rows::{LIST, STAT, UNREADABLE};
use read_regular::PathKind;
use std::path::Path;

pub(super) fn denied_now(kind: &str, path: &Path) -> bool {
    match read_regular::look(path) {
        PathKind::Special => true,
        PathKind::Regular { .. } if kind == LIST => true,
        _ if kind == LIST => std::fs::read_dir(path).is_err_and(|e| super::error_state::error_state(&e) == UNREADABLE),
        PathKind::Unreadable => true,
        PathKind::Regular { readable } => kind != STAT && !readable,
        PathKind::Directory | PathKind::Absent => false,
    }
}

#[cfg(all(test, unix))]
#[path = "denied_now_tests.rs"]
mod denied_now_tests;
