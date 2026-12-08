//! select_checks: the checks a call names, by id, by folder, by the code they cover, and by level (spec s6).
use std::cell::OnceCell;

use checks::{Check, Cover};

use super::path_selects;

/// The checks `selectors` and `level` name, in the given order. Selectors are repository-relative as written, and a
/// trailing `/` is ignored. No selectors, `""` or `"."` names every check. A selector equal to a declared check's id
/// names that check and every check whose check file is in a folder of that name or below it. Any other selector names
/// checks only when it is a path git tracks (`tracked`, the caller's `index_paths`: git's index for the checked-out
/// paths, plus every path not checked out, in a jj folder as `@` holds them, holds a file equal to it or under it):
/// every check whose check file is in that folder or below it, and every check with a
/// `covers` whose cover the path reaches (`path_selects`, with the package paths `cover` gives): a tracked file at or
/// under the path that `checks::in_cover` covers, so never through the paths no check covers (`is_never_covered`, spec
/// s4) or the check's own results file. A package cover that cannot be resolved (`cover` gives `Err`) is named by every
/// tracked path, so its `broken` report shows. A check with no `covers` is named by a path through its check file's
/// folder alone.
/// Any other selector names nothing. `cover` is asked only for path selectors, once per check at most. A level, when
/// given, keeps only the checks of that level.
pub fn select_checks<'a>(
    checks: &'a [Check],
    selectors: &[String],
    level: Option<&str>,
    tracked: &[String],
    cover: &dyn Fn(&Check) -> CoverSet,
) -> Vec<&'a Check> {
    let selectors: Vec<(&str, Selector)> = selectors
        .iter()
        .map(|selector| selector.trim_end_matches('/'))
        .map(|selector| (selector, selector_kind(selector, checks, tracked)))
        .collect();
    checks
        .iter()
        .filter(|check| {
            let cover_set = OnceCell::new();
            selectors.is_empty()
                || selectors.iter().any(|(selector, kind)| match kind {
                    Selector::All => true,
                    Selector::Id => *selector == check.id.as_str() || in_folder(selector, check),
                    Selector::Path => {
                        in_folder(selector, check)
                            || (check.cover != Cover::Repository
                                && match cover_set.get_or_init(|| cover(check)) {
                                    Ok(package) => path_selects(check, package, tracked, selector),
                                    Err(_) => true,
                                })
                    }
                    Selector::Nothing => false,
                })
        })
        .filter(|check| level.is_none() || check.level.as_deref() == level)
        .collect()
}

/// A check's package paths as `selection_cover` gives them: empty for a repository or paths cover, `Err` a package it
/// cannot resolve.
type CoverSet = Result<Vec<String>, String>;

/// What one selector, its trailing `/` taken off, stands for.
enum Selector {
    All,
    Id,
    Path,
    Nothing,
}

fn selector_kind(selector: &str, checks: &[Check], tracked: &[String]) -> Selector {
    if selector.is_empty() || selector == "." {
        Selector::All
    } else if checks.iter().any(|check| check.id == selector) {
        Selector::Id
    } else if tracked.iter().any(|file| is_at_or_under(file, selector)) {
        Selector::Path
    } else {
        Selector::Nothing
    }
}

/// `check`'s check file is in the folder `selector` or below it.
fn in_folder(selector: &str, check: &Check) -> bool {
    let folder = check.file.rsplit_once('/').map_or("", |(folder, _)| folder);
    is_at_or_under(folder, selector)
}

/// `path` is `folder` or lies under it, matched on whole segments.
fn is_at_or_under(path: &str, folder: &str) -> bool {
    path.strip_prefix(folder).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}
