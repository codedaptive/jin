//! covered_left_out: every path the folder left out that a selected check takes in, with the checks taking it in, for
//! `ccjin run`'s and `ccjin learn`'s refusal (spec s8: a path under `covers` or `also` that is not checked out; s7: a
//! check's own file and receipts).
use checks::{cover_item_covers, is_never_covered, Check, Cover};
use std::collections::{BTreeMap, BTreeSet};

/// A check's package cover: `Ok(Some(paths))` resolved, `Ok(None)` unresolvable, `Err(text)` a read failure.
type Package<'a> = dyn Fn(&Check) -> Result<Option<Vec<String>>, String> + 'a;

/// Every path of `left_out` that at least one check of `selected` takes in, sorted by path and each once, with the ids
/// of every selected check taking it in, sorted and each once; empty when none is. Every check takes in its own check
/// file (`check.file`) and `validation/jin` with everything under it, whatever its cover. Any other path
/// `is_never_covered` names (another check's `jin.toml`, `.jin/`) is never taken in. Every other path is taken in by
/// `also` and by `covers`: the whole repository takes in every path, a path cover what its items cover, and a package
/// cover what `package` resolves it to, nothing when `package` gives `Ok(None)`. `package` is called at most once per
/// check, and only when a path reaches the cover test, so a refusal over the check's own files never depends on it;
/// its `Err` is returned as it is. `starts` and pinning files are not looked at: the spec names covers and also.
pub(crate) fn covered_left_out(
    selected: &[Check],
    left_out: &[String],
    package: &Package<'_>,
) -> Result<Vec<(String, Vec<String>)>, String> {
    let mut found: BTreeMap<&String, BTreeSet<&String>> = BTreeMap::new();
    for check in selected {
        let mut resolved: Option<Vec<String>> = None;
        for path in left_out {
            let takes_in = if is_own(check, path) {
                true
            } else if is_never_covered(path) {
                false
            } else if check.also.iter().any(|item| cover_item_covers(item, path)) {
                true
            } else {
                match &check.cover {
                    Cover::Repository => true,
                    Cover::Paths(items) => items.iter().any(|item| cover_item_covers(item, path)),
                    Cover::Package(_) => {
                        if resolved.is_none() {
                            resolved = Some(package(check)?.unwrap_or_default());
                        }
                        resolved.iter().flatten().any(|item| cover_item_covers(item, path))
                    }
                }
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
