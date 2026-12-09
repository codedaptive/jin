//! `resolve_traced_path`: the absolute path a traced call named, from the path it passed and the folder it was
//! relative to.

use std::path::{Path, PathBuf};

/// `path` made absolute against `base` (the process's working folder or the folder descriptor's target, as read
/// from `/proc` at the call). A path with a root is kept as named; a relative one is joined onto `base`, which must
/// itself have a root, else `None`. An empty path is `base` when `empty_is_base` (an `*at` call with
/// `AT_EMPTY_PATH` names the folder descriptor's own file), else `None` (the call fails with no file named). The
/// result drops `.` and repeated separators but keeps `..`: removing `a/..` without the file system is wrong when
/// `a` is a symbolic link.
pub(crate) fn resolve_traced_path(path: &Path, base: Option<&Path>, empty_is_base: bool) -> Option<PathBuf> {
    let base = base.filter(|base| base.has_root());
    let full = if path.as_os_str().is_empty() {
        base.filter(|_| empty_is_base)?.to_path_buf()
    } else if path.has_root() {
        path.to_path_buf()
    } else {
        base?.join(path)
    };
    Some(full.components().collect())
}
