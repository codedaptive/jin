//! `unhashed_content`: the answer for a path that hash-object cannot read, found without git.

use super::PathContent;
use std::path::Path;

/// Missing when nothing is at `path` (not followed through a symlink), Folder when a folder is; None for
/// anything else (a file or a symlink), which is left for hash-object. The fork's `lstatSync` step
/// (checkpoint.ts:207-213).
pub(crate) fn unhashed_content(path: &Path) -> Option<PathContent> {
    match std::fs::symlink_metadata(path) {
        Err(_) => Some(PathContent::Missing),
        Ok(meta) if meta.is_dir() => Some(PathContent::Folder),
        Ok(_) => None,
    }
}
