//! `path_from_bytes`: the path a raw byte name from git stands for.

use super::VcsError;
use std::path::PathBuf;

/// The path git printed as `bytes`: those very bytes, since a unix file name is any bytes but NUL and `/`.
#[cfg(unix)]
pub(crate) fn path_from_bytes(bytes: &[u8]) -> Result<PathBuf, VcsError> {
    Ok(PathBuf::from(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(bytes)))
}

/// The path git printed as `bytes`, which must be UTF-8: off unix a path is not raw bytes, and a lossy decode
/// would name a different file. Failed when the bytes are not UTF-8.
#[cfg(not(unix))]
pub(crate) fn path_from_bytes(bytes: &[u8]) -> Result<PathBuf, VcsError> {
    String::from_utf8(bytes.to_vec())
        .map(PathBuf::from)
        .map_err(|_| VcsError::Failed("path is not valid UTF-8".into()))
}
