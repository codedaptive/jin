use crate::{PathKind, PathShape};

impl From<PathKind> for PathShape {
    fn from(kind: PathKind) -> Self {
        match kind {
            PathKind::Regular { .. } => Self::Regular,
            PathKind::Directory => Self::Directory,
            PathKind::Special => Self::Special,
            PathKind::Absent => Self::Absent,
            PathKind::Unreadable => Self::Unreadable,
        }
    }
}

#[cfg(all(test, unix))]
#[path = "path_shape_from_kind_tests.rs"]
mod path_shape_from_kind_tests;
