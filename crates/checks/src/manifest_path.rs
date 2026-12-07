//! `manifest_path`: the path of a folder's `Cargo.toml`.

use crate::folder_file::folder_file;
use crate::manifest_file::MANIFEST_FILE;

/// The repository-relative path of the `Cargo.toml` in `folder` (`.` is the top).
pub(crate) fn manifest_path(folder: &str) -> String {
    folder_file(folder, MANIFEST_FILE)
}

#[cfg(test)]
#[path = "manifest_path_tests.rs"]
mod manifest_path_tests;
