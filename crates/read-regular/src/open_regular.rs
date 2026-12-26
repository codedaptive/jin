use crate::{PathKind, PathShape};
use std::{
    fs::{File, Metadata},
    path::Path,
};

pub(crate) fn open_regular(path: &Path) -> Result<(File, Metadata), PathKind> {
    require_regular(&std::fs::metadata(path).map_err(|e| PathKind::from(&e))?)?;
    opened(path)
}

fn opened(path: &Path) -> Result<(File, Metadata), PathKind> {
    let file = open_without_waiting(path).map_err(|_| kind_after_failed_open(path))?;
    let meta = file.metadata().map_err(|e| PathKind::from(&e))?;
    require_regular(&meta)?;
    Ok((file, meta))
}

fn kind_after_failed_open(path: &Path) -> PathKind {
    match std::fs::metadata(path) {
        Err(e) => PathKind::from(&e),
        Ok(meta) => require_regular(&meta).err().unwrap_or(PathKind::Regular { readable: false }),
    }
}

fn require_regular(meta: &Metadata) -> Result<(), PathKind> {
    match PathShape::from(meta) {
        PathShape::Directory => Err(PathKind::Directory),
        PathShape::Special => Err(PathKind::Special),
        PathShape::Regular | PathShape::Absent | PathShape::Unreadable => Ok(()),
    }
}

#[cfg(unix)]
fn open_without_waiting(path: &Path) -> std::io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY).open(path)
}

#[cfg(not(unix))]
fn open_without_waiting(path: &Path) -> std::io::Result<File> {
    File::open(path)
}

#[cfg(all(test, unix))]
#[path = "open_regular_tests.rs"]
mod open_regular_tests;
