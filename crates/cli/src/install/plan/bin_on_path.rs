//! `bin_on_path`: whether a folder is one of PATH's folders.

use std::ffi::OsStr;
use std::path::Path;

/// Whether `bin_dir` is one of the folders of `path_var`, compared as paths; never when PATH is unset (`None`).
pub(crate) fn bin_on_path(path_var: Option<&OsStr>, bin_dir: &Path) -> bool {
    path_var.is_some_and(|var| std::env::split_paths(var).any(|dir| dir == bin_dir))
}
