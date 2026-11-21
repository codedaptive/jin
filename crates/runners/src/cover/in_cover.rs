//! `in_cover`: whether a check covers one path of its folder.

use checks::{Check, Cover};

use crate::run::pinning_files_for;

/// Whether `check` covers the repository-relative `path`, where `package` holds the paths its package cover stands
/// for (`checks::package_cover`; read only for `Cover::Package`).
///
/// The check's own results file is never covered: the run writes it, and it is moved aside before the run, so it is the
/// run's output and not code. `Cover::Repository` covers every other path. `Cover::Paths` covers a path at or under one
/// of its paths, and `Cover::Package` one at or under one of `package`'s paths; both also cover a path at or under one
/// of `also` (`""` and `"."` are the whole repository), the file `starts` names, and the pinning files of the runner
/// the check names, whatever its kind, read through the seam (`pinning_files_for`: each runner names its own, none for
/// a check with no runner).
pub(crate) fn in_cover(path: &str, check: &Check, package: &[String]) -> bool {
    if check.results.as_deref() == Some(path) {
        return false;
    }
    match &check.cover {
        Cover::Repository => true,
        Cover::Paths(paths) => in_bases(path, check, paths),
        Cover::Package(_) => in_bases(path, check, package),
    }
}

fn in_bases(path: &str, check: &Check, bases: &[String]) -> bool {
    bases.iter().chain(&check.also).any(|base| is_at_or_under(path, base))
        || check.starts.as_deref() == Some(path)
        || pinning_files_for(check.runner.as_deref()).contains(&path)
}

/// `/`-bounded: `src` covers `src` and `src/a`, not `srcx`.
fn is_at_or_under(path: &str, base: &str) -> bool {
    let base = base.trim_end_matches('/');
    if base.is_empty() || base == "." {
        return true;
    }
    path.strip_prefix(base).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}
