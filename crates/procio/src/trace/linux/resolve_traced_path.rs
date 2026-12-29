use read_regular::PathKind;
use std::io;
use std::path::{Path, PathBuf};

pub(crate) fn resolve_traced_path(path: &Path, base: Option<&Path>, empty_is_base: bool) -> io::Result<Option<PathBuf>> {
    let path = if path.has_root() {
        path.to_path_buf()
    } else if path.as_os_str().is_empty() {
        let Some(dir) = base.filter(|dir| empty_is_base && dir.has_root()) else { return Ok(None) };
        dir.to_path_buf()
    } else {
        let dir = base.ok_or(io::ErrorKind::InvalidData)?;
        if !dir.has_root() {
            return Ok(None);
        }
        let mut full = dir.as_os_str().to_owned();
        if !full.as_encoded_bytes().ends_with(b"/") {
            full.push("/");
        }
        full.push(path);
        PathBuf::from(full)
    };
    if !path.is_absolute() {
        return Ok(Some(plain_path::plain(&path)));
    }
    plain_path::key(&path, |e| PathKind::from(e) == PathKind::Absent).map(Some)
}
