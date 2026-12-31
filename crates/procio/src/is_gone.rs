use read_regular::{shape, PathKind, PathShape};
use std::io;
use std::path::Path;

pub(crate) fn is_gone(path: &Path, error: &io::Error) -> bool {
    gone(PathKind::from(error), || shape(path))
}

fn gone(removal: PathKind, look: impl FnOnce() -> PathShape) -> bool {
    removal == PathKind::Absent && look() == PathShape::Absent
}

#[cfg(test)]
#[path = "is_gone_tests.rs"]
mod tests;
