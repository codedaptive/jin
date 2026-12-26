use crate::{PathKind, PathShape};
use std::path::Path;

pub fn shape(path: &Path) -> PathShape {
    match std::fs::metadata(path) {
        Ok(meta) => PathShape::from(&meta),
        Err(e) => PathShape::from(PathKind::from(&e)),
    }
}

#[cfg(all(test, unix))]
#[path = "shape_tests.rs"]
mod shape_tests;
