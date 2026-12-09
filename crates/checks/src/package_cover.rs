//! `package_cover`: the repository paths a cargo check's `covers = "package"` stands for, with the error as text.

use crate::{resolve_package_cover, Check, RepoReader};

/// `resolve_package_cover`, with its error as the text it prints. A caller that must tell a read failure (the run
/// could not finish) from a package cover that cannot be resolved calls `resolve_package_cover` and asks
/// `CoverError::is_read_failure`.
pub fn package_cover(check: &Check, reader: &dyn RepoReader) -> Result<Vec<String>, String> {
    resolve_package_cover(check, reader).map_err(|e| e.to_string())
}

#[cfg(test)]
#[path = "package_cover_tests.rs"]
mod package_cover_tests;
