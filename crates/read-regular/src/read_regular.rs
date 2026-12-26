use crate::PathRead;
use std::{
    io::{Error, ErrorKind},
    path::Path,
};

pub fn read_regular(path: &Path) -> PathRead {
    match std::fs::metadata(path) {
        Err(e) => from_error(&e),
        Ok(meta) if meta.is_dir() => PathRead::Directory,
        Ok(meta) if !meta.is_file() => PathRead::Special,
        Ok(_) => opened(path),
    }
}

#[cfg(unix)]
fn opened(path: &Path) -> PathRead {
    use std::{io::Read, os::unix::fs::OpenOptionsExt};
    let read = || -> std::io::Result<PathRead> {
        let mut file =
            std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY).open(path)?;
        let meta = file.metadata()?;
        if meta.is_dir() {
            return Ok(PathRead::Directory);
        }
        if !meta.is_file() {
            return Ok(PathRead::Special);
        }
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        Ok(PathRead::Bytes(bytes))
    };
    read().unwrap_or_else(|e| from_error(&e))
}

#[cfg(not(unix))]
fn opened(path: &Path) -> PathRead {
    std::fs::read(path).map_or_else(|e| from_error(&e), PathRead::Bytes)
}

fn from_error(e: &Error) -> PathRead {
    match e.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory => PathRead::Absent,
        _ => PathRead::Unreadable,
    }
}

#[cfg(all(test, unix))]
#[path = "read_regular_tests.rs"]
mod read_regular_tests;
