//! `read_folder`: `read_folder_typed` with its error as its text, the form cli's callers take.
//!
//! It starts git through `read_folder_typed`, so it has no unit tests.

use std::path::Path;

use super::{read_folder_typed, FolderRead};

/// The folder read at `repo_root`, as `read_folder_typed` gives it: the same entries, and on failure the same text,
/// without the error's kind.
pub fn read_folder(repo_root: &Path) -> Result<FolderRead, String> {
    read_folder_typed(repo_root).map_err(|error| error.text)
}
