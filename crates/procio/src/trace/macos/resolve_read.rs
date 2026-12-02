//! `resolve_read`: a path a traced process named, made absolute against the folder it was named in.

use std::path::{Path, PathBuf};

/// `path` when `base` is empty (the library leaves it empty for an absolute path); else `base` joined with `path`,
/// rebuilt from its components so an interior `.` and doubled separators go. `..` is kept: through a symbolic link
/// it need not name the parent, and the file system is never read to find out.
pub(crate) fn resolve_read(base: &Path, path: &Path) -> PathBuf {
    if base.as_os_str().is_empty() {
        return path.to_path_buf();
    }
    base.join(path).components().collect()
}
