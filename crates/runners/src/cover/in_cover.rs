//! `in_cover`: whether a check covers one path of its folder.

use checks::{Check, Cover};

use crate::cargo::pinning_files;

/// Whether `check` covers the repository-relative `path`.
///
/// The check's own results file is never covered: the run writes it, and it is moved aside before the run, so it
/// is the run's output and not code. `Cover::Repository` covers every other path, and so does `Cover::Package`:
/// the package is not resolved against its manifest here, and the widest cover is the safe one, since it can only
/// make a receipt stale more often, never answer for code it did not see. `Cover::Paths` covers a path at or under
/// one of its paths or of `also` (`""` and `"."` are the whole repository), the file `starts` names, and the
/// runner's pinning files (cargo's lock and toolchain files; none for other runners).
pub(crate) fn in_cover(path: &str, check: &Check) -> bool {
    if check.results.as_deref() == Some(path) {
        return false;
    }
    match &check.cover {
        Cover::Repository | Cover::Package(_) => true,
        Cover::Paths(paths) => {
            paths.iter().chain(&check.also).any(|base| is_at_or_under(path, base))
                || check.starts.as_deref() == Some(path)
                || runner_pinning_files(check).contains(&path)
        }
    }
}

fn runner_pinning_files(check: &Check) -> &'static [&'static str] {
    match check.runner.as_deref() {
        Some("cargo") => pinning_files(),
        _ => &[],
    }
}

/// `/`-bounded: `src` covers `src` and `src/a`, not `srcx`.
fn is_at_or_under(path: &str, base: &str) -> bool {
    let base = base.trim_end_matches('/');
    if base.is_empty() || base == "." {
        return true;
    }
    path.strip_prefix(base).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}
