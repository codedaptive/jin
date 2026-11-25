//! `parse_untracked_entries`: NUL-separated names from git, as paths with their bytes kept.

use super::path_from_bytes::path_from_bytes;
use super::VcsError;
use std::path::PathBuf;

/// The NUL-separated pieces of `stdout`, empty pieces dropped, order and repeats kept, each the path
/// `path_from_bytes` gives: its raw bytes on unix; off unix Failed for the whole output when one is not UTF-8, since a
/// lossy decode would name another file.
pub(crate) fn parse_untracked_entries(stdout: &[u8]) -> Result<Vec<PathBuf>, VcsError> {
    stdout.split(|&byte| byte == 0).filter(|piece| !piece.is_empty()).map(path_from_bytes).collect()
}
