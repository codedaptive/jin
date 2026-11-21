//! is_check_file: whether a repository path names a check file.

/// `path`'s last `/` segment is exactly `tensile.toml`, case and all.
pub(crate) fn is_check_file(path: &str) -> bool {
    path.rsplit('/').next() == Some("tensile.toml")
}
