//! `is_executable`: whether a path is a program that can be started. Looks at the file only; runs nothing.
//!
//! No sibling unit tests: it reads the filesystem. It is proved by the tests in `which_in_tests.rs` and
//! `tests/which_for.rs`.

use std::path::Path;

/// A regular file with an execute bit set for anyone.
#[cfg(unix)]
pub(crate) fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata().is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

/// A regular file: outside unix there is no execute bit to read.
#[cfg(not(unix))]
pub(crate) fn is_executable(path: &Path) -> bool {
    path.is_file()
}
