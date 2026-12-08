//! `in_cover`: whether a check covers one repository-relative path.

use crate::{cover_item_covers, is_never_covered, Check, Cover};

/// Whether `check` covers the repository-relative `path`, where `package` holds the paths its package cover stands
/// for (`package_cover`; read only for `Cover::Package`) and `pins` the pinning files of the check's runner.
///
/// The never-covered paths (`is_never_covered`: `validation/jin/` and `.jin/` at the top, and every `jin.toml` at the
/// top or in any folder) and the check's own results file are never covered: the folders and the results file hold
/// what runs write, not code, and a check file's definitions are already in each receipt's key.
/// `Cover::Repository` covers every other path.
/// `Cover::Paths` items, `Cover::Package`'s paths and `also` are matched by `cover_item_covers`: a path covers itself
/// and what is under it, `""` and `"."` the whole repository, and a glob what it matches and what is under a folder it
/// matches. `Cover::Paths` and `Cover::Package` also cover the file `starts` names and the files in `pins`, which the
/// caller takes from the runner the check names (`runners::pinning_files_for(check.runner.as_deref())`: each runner
/// names its own, none for a check with no runner); passing empty `pins` means no pinning files are covered.
pub fn in_cover(path: &str, check: &Check, package: &[String], pins: &[&str]) -> bool {
    if is_never_covered(path) || check.results.as_deref() == Some(path) {
        return false;
    }
    match &check.cover {
        Cover::Repository => true,
        Cover::Paths(paths) => in_bases(path, check, paths, pins),
        Cover::Package(_) => in_bases(path, check, package, pins),
    }
}

fn in_bases(path: &str, check: &Check, bases: &[String], pins: &[&str]) -> bool {
    bases.iter().chain(&check.also).any(|base| cover_item_covers(base, path))
        || check.starts.as_deref() == Some(path)
        || pins.contains(&path)
}

#[cfg(test)]
#[path = "in_cover_tests.rs"]
mod in_cover_tests;
