//! covered_left_out: every path the folder left out that a selected check takes in, with the checks taking it in, for
//! `ccjin run`'s and `ccjin learn`'s refusal (spec s8: a covered path that is not checked out; s7: a check's own file
//! and receipts).
use checks::{in_cover, Check, Cover};
use std::collections::{BTreeMap, BTreeSet};

/// A check's package cover: `Ok(Some(paths))` resolved, `Ok(None)` unresolvable, `Err(text)` a read failure.
type Package<'a> = dyn Fn(&Check) -> Result<Option<Vec<String>>, String> + 'a;

/// Every path of `left_out` that at least one check of `selected` takes in, sorted by path and each once, with the ids
/// of every selected check taking it in, sorted and each once; empty when none is. Every check takes in its own check
/// file (`check.file`) and `validation/jin` with everything under it, whatever its cover. Other paths are taken in
/// when `receipts::is_covered_path` holds for the check's `ignore` and `also` (`receipts::check_cover_rules`; an
/// ignored path drops out unless `also` names it) and `checks::in_cover` covers it with the runner's pins
/// (`runners::pinning_files_for`). A package cover is resolved by `package` only for a path past both of those, at
/// most once per check, so a refusal over the check's own files never depends on it; `Ok(None)` resolves to no paths,
/// and its `Err` is returned as it is.
pub(crate) fn covered_left_out(
    selected: &[Check],
    left_out: &[String],
    package: &Package<'_>,
) -> Result<Vec<(String, Vec<String>)>, String> {
    let mut found: BTreeMap<&String, BTreeSet<&String>> = BTreeMap::new();
    for check in selected {
        let pins = runners::pinning_files_for(check.runner.as_deref());
        let rules = receipts::check_cover_rules(check);
        let mut resolved: Option<Vec<String>> = None;
        for path in left_out {
            let takes_in = if is_own(check, path) {
                true
            } else if !receipts::is_covered_path(path, &rules) {
                false
            } else if in_cover(path, check, &[], pins) {
                true
            } else if matches!(check.cover, Cover::Package(_)) {
                if resolved.is_none() {
                    resolved = Some(package(check)?.unwrap_or_default());
                }
                in_cover(path, check, resolved.as_deref().unwrap_or_default(), pins)
            } else {
                false
            };
            if takes_in {
                found.entry(path).or_default().insert(&check.id);
            }
        }
    }
    Ok(found.into_iter().map(|(path, ids)| (path.clone(), ids.into_iter().cloned().collect())).collect())
}

/// True for `check`'s own check file and for `validation/jin` or anything under it.
fn is_own(check: &Check, path: &str) -> bool {
    path == check.file
        || path.strip_prefix("validation/jin").is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}
