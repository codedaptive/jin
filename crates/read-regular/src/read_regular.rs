use crate::{PathKind, PathRead, is_executable::is_executable, open_regular::open_regular};
use std::{io::Read, path::Path};

pub fn read_regular(path: &Path) -> PathRead {
    let (mut file, meta) = match open_regular(path) {
        Ok(opened) => opened,
        Err(kind) => return without_bytes(kind),
    };
    let mut bytes = Vec::new();
    match file.read_to_end(&mut bytes) {
        Ok(_) => PathRead::Bytes { bytes, executable: is_executable(&meta) },
        Err(e) => without_bytes(PathKind::from(&e)),
    }
}

fn without_bytes(kind: PathKind) -> PathRead {
    match kind {
        PathKind::Directory => PathRead::Directory,
        PathKind::Special => PathRead::Special,
        PathKind::Absent => PathRead::Absent,
        PathKind::Regular { .. } | PathKind::Unreadable => PathRead::Unreadable,
    }
}

#[cfg(all(test, unix))]
#[path = "read_regular_tests.rs"]
mod read_regular_tests;
