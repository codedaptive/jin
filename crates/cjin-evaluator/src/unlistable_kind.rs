use read_regular::PathKind;
use std::path::Path;

pub(super) fn unlistable_kind(path: &Path) -> bool {
    matches!(read_regular::look(path), PathKind::Special | PathKind::Regular { .. })
}

#[cfg(all(test, unix))]
#[path = "unlistable_kind_tests.rs"]
mod unlistable_kind_tests;
