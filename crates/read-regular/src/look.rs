use crate::{PathKind, open_regular::open_regular};
use std::path::Path;

pub fn look(path: &Path) -> PathKind {
    match open_regular(path) {
        Ok(_) => PathKind::Regular { readable: true },
        Err(kind) => kind,
    }
}

#[cfg(all(test, unix))]
#[path = "look_tests.rs"]
mod look_tests;
