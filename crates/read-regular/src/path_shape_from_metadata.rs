use crate::PathShape;
use std::fs::Metadata;

impl From<&Metadata> for PathShape {
    fn from(meta: &Metadata) -> Self {
        if meta.is_dir() {
            return Self::Directory;
        }
        if !meta.is_file() {
            return Self::Special;
        }
        Self::Regular
    }
}

#[cfg(all(test, unix))]
#[path = "path_shape_from_metadata_tests.rs"]
mod path_shape_from_metadata_tests;
