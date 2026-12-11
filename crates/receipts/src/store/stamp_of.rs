use std::path::Path;

use super::FileStamp;

/// The stamp of the file at `path`, a link followed as `fs::read` follows it; `None` when its metadata cannot be
/// read.
#[cfg(unix)]
pub(super) fn stamp_of(path: &Path) -> Option<FileStamp> {
    use std::os::unix::fs::MetadataExt;

    let meta = std::fs::metadata(path).ok()?;
    let nanos = |seconds: i64, nanos: i64| i128::from(seconds) * 1_000_000_000 + i128::from(nanos);
    Some(FileStamp {
        size: meta.size(),
        mtime_ns: nanos(meta.mtime(), meta.mtime_nsec()),
        ctime_ns: nanos(meta.ctime(), meta.ctime_nsec()),
        dev: meta.dev(),
        ino: meta.ino(),
    })
}

/// Always `None`: std gives no change time on this platform, so a stamp could not rule out an edit that put the
/// modification time back. With no stamp, each directory file is read again on every load and a saved index is never
/// used as it is.
#[cfg(not(unix))]
pub(super) fn stamp_of(_path: &Path) -> Option<FileStamp> {
    None
}
