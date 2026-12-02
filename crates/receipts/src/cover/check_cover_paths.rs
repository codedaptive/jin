use checks::{Check, Cover};

use super::cover_paths;

/// The paths to list a check's covered entries under, sorted and unique; `None` is the whole repository.
///
/// A `covers` list is listed by `cover_paths`: its paths plus the check's `also` paths, the file its command starts
/// and the `pinning` paths the caller adds, or `None` when it holds `.`. The whole repository and a package both give
/// `None`: a package is not resolved here, and listing everything can only cover more, never less. A caller with the
/// commit's tree resolves a package to its paths itself and lists them with `cover_paths` (`proof_at_commit` does).
pub fn check_cover_paths(check: &Check, pinning: &[String]) -> Option<Vec<String>> {
    match &check.cover {
        Cover::Paths(paths) => cover_paths(paths, check, pinning),
        Cover::Repository | Cover::Package(_) => None,
    }
}
