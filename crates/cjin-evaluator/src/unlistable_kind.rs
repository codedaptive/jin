use read_regular::PathShape;
use std::path::Path;

pub(super) fn unlistable_kind(path: &Path) -> bool {
    matches!(read_regular::shape(path), PathShape::Special | PathShape::Regular)
}

#[cfg(all(test, unix))]
#[path = "unlistable_kind_tests.rs"]
mod unlistable_kind_tests;
