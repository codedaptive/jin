//! `is_jj_path`: whether an entry is jj's own, by the last name of its path.

use std::path::Path;

use super::is_jj_name::is_jj_name;

/// Whether the entry at `full` is a `.jj` entry by its last name, judged without reading the disk. A path with no
/// last name (empty, or ending in `..`) is not one.
pub(crate) fn is_jj_path(full: &Path) -> bool {
    full.file_name().and_then(|name| name.to_str()).is_some_and(is_jj_name)
}
