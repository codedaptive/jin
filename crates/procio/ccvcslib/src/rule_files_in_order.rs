//! `rule_files_in_order`: the working copy's exclude file and the configured ignore-rule files, in reading order.

use super::VcsError;
use std::path::PathBuf;

/// `exclude` (when there is one) first, then `configured` in order. A failed configuration read still gives
/// `exclude` alone, since the fork's `readGitExcludeExtraPatterns` (4fdda779 src/extraction/index.ts:567-594) reads
/// the exclude file (:569-576) whatever its config call (:577-592) answers; with no `exclude` the error is returned.
pub(crate) fn rule_files_in_order(
    exclude: Option<PathBuf>,
    configured: Result<Vec<PathBuf>, VcsError>,
) -> Result<Vec<PathBuf>, VcsError> {
    match (exclude, configured) {
        (exclude, Ok(configured)) => Ok(exclude.into_iter().chain(configured).collect()),
        (Some(exclude), Err(_)) => Ok(vec![exclude]),
        (None, Err(error)) => Err(error),
    }
}
