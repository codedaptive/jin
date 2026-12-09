//! `package_paths`: the paths a check's package cover stands for.

use checks::{Check, Cover, RepoReader};

/// For `Cover::Package`, the paths `checks::package_cover` resolves it to, reading package manifests through
/// `reader`; its error is returned as it is. Any other cover stands for no package paths: an empty list.
pub(crate) fn package_paths(reader: &dyn RepoReader, check: &Check) -> Result<Vec<String>, String> {
    match check.cover {
        Cover::Package(_) => checks::package_cover(check, reader),
        Cover::Repository | Cover::Paths(_) => Ok(Vec::new()),
    }
}
