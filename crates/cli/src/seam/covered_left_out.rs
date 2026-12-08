//! covered_left_out: every path the folder left out that a selected check takes in, with the checks taking it in, for
//! `ccjin run`'s and `ccjin learn`'s refusal (spec s8: a covered path that is not checked out; s7: a check's own file
//! and receipts).
use checks::{Check, Cover};
use std::collections::{BTreeMap, BTreeSet};

/// A check's package cover: `Ok(Some(paths))` resolved, `Ok(None)` unresolvable, `Err(text)` a read failure.
type Package<'a> = dyn Fn(&Check) -> Result<Option<Vec<String>>, String> + 'a;

/// Every path of `left_out` that at least one check of `selected` takes in, sorted by path and each once, with the ids
/// of every selected check taking it in, sorted and each once; empty when none is. Every check takes in its own check
/// file (`check.file`) and `validation/jin` with everything under it, whatever its cover; other paths when
/// `runners::takes_in` does, the rule the covered-code hash is taken by. A package cover is resolved by `package` only
/// for a path that `receipts::is_covered_path` holds (the check's `ignore` and `also` admit it) and that
/// `checks::in_cover` does not cover without the package paths, at most once per check, so a refusal over the check's
/// own files, its `also` or what it ignores never depends on it; `Ok(None)` resolves to no paths, and its `Err` is
/// returned as it is.
pub(crate) fn covered_left_out(
    selected: &[Check],
    left_out: &[String],
    package: &Package<'_>,
) -> Result<Vec<(String, Vec<String>)>, String> {
    let mut found: BTreeMap<&String, BTreeSet<&String>> = BTreeMap::new();
    for check in selected {
        let rules = receipts::check_cover_rules(check);
        let mut resolved: Option<Vec<String>> = None;
        for path in left_out {
            let takes_in = is_own(check, path)
                || runners::takes_in(path, check, &[])
                || (matches!(check.cover, Cover::Package(_))
                    && receipts::is_covered_path(path, &rules)
                    && runners::takes_in(path, check, resolve(&mut resolved, check, package)?));
            if takes_in {
                found.entry(path).or_default().insert(&check.id);
            }
        }
    }
    Ok(found.into_iter().map(|(path, ids)| (path.clone(), ids.into_iter().cloned().collect())).collect())
}

/// `check`'s package paths, asked of `package` the first time and kept in `slot` after; `Ok(None)` is no paths.
fn resolve<'s>(
    slot: &'s mut Option<Vec<String>>,
    check: &Check,
    package: &Package<'_>,
) -> Result<&'s [String], String> {
    if slot.is_none() {
        *slot = Some(package(check)?.unwrap_or_default());
    }
    Ok(slot.as_deref().unwrap_or_default())
}

/// True for `check`'s own check file and for `validation/jin` or anything under it.
fn is_own(check: &Check, path: &str) -> bool {
    path == check.file
        || path.strip_prefix("validation/jin").is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}
