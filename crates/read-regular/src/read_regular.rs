use crate::{PathKind, PathRead, open_regular::open_regular};
use std::{fs::Metadata, io::Read, path::Path};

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
        PathKind::Regular | PathKind::Unreadable => PathRead::Unreadable,
    }
}

#[cfg(unix)]
fn is_executable(meta: &Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn is_executable(_meta: &Metadata) -> bool {
    false
}

#[cfg(all(test, unix))]
#[path = "read_regular_tests.rs"]
mod read_regular_tests;
