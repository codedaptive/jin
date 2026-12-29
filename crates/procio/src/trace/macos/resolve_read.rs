use read_regular::PathKind;
use std::io;
use std::path::{Path, PathBuf};

pub(crate) fn resolve_read(base: &Path, path: &Path) -> io::Result<PathBuf> {
    if path.is_relative() && base.is_relative() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    plain_path::key(&base.join(path), |e| PathKind::from(e) == PathKind::Absent)
}
