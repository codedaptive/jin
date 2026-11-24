//! `parse_utf8_paths`: NUL-separated paths from git, as text.

use super::VcsError;

/// The NUL-separated pieces of `stdout`, empty pieces dropped, order and repeats kept. Failed, naming the piece
/// (lossy), when one is not UTF-8: a path given back as text must name the file git listed, and a lossy decode would
/// name another.
pub(crate) fn parse_utf8_paths(stdout: &[u8]) -> Result<Vec<String>, VcsError> {
    stdout
        .split(|byte| *byte == 0)
        .filter(|piece| !piece.is_empty())
        .map(|piece| {
            String::from_utf8(piece.to_vec()).map_err(|_| {
                VcsError::Failed(format!("the path {} is not UTF-8", String::from_utf8_lossy(piece)))
            })
        })
        .collect()
}
