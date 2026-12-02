//! `in_cover`: whether a check covers one path of its folder.

use checks::{cover_item_covers, is_never_covered, Check, Cover};

use crate::run::pinning_files_for;

/// Whether `check` covers the repository-relative `path`, where `package` holds the paths its package cover stands
/// for (`checks::package_cover`; read only for `Cover::Package`).
///
/// The never-covered paths (`checks::is_never_covered`: `validation/jin/` and `.jin/` at the top, and every `jin.toml`
/// at the top or in any folder) and the check's own results file are never covered: the folders and the results file
/// hold what runs write, not code, and a check file's definitions are already in each receipt's key.
/// `Cover::Repository` covers every other path.
/// `Cover::Paths` items, `Cover::Package`'s paths and `also` are matched by `checks::cover_item_covers`: a path covers
/// itself and what is under it, `""` and `"."` the whole repository, and a glob what it matches and what is under a
/// folder it matches. `Cover::Paths` and `Cover::Package` also cover the file `starts` names and the pinning files of
/// the runner the check names, whatever its kind, read through the seam (`pinning_files_for`: each runner names its
/// own, none for a check with no runner).
pub(crate) fn in_cover(path: &str, check: &Check, package: &[String]) -> bool {
    if is_never_covered(path) || check.results.as_deref() == Some(path) {
        return false;
    }
    match &check.cover {
        Cover::Repository => true,
        Cover::Paths(paths) => in_bases(path, check, paths),
        Cover::Package(_) => in_bases(path, check, package),
    }
}

fn in_bases(path: &str, check: &Check, bases: &[String]) -> bool {
    bases.iter().chain(&check.also).any(|base| cover_item_covers(base, path))
        || check.starts.as_deref() == Some(path)
        || pinning_files_for(check.runner.as_deref()).contains(&path)
}
