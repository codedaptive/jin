//! `covered_changes`: the covered paths that differ between a run's before and after reads of its folder.

use std::collections::{BTreeMap, BTreeSet};

use checks::Check;
use receipts::{check_cover_rules, entry_digest, CoverEntry, CoverRules};

use super::takes_in_with;
use crate::run::pinning_files_for;

/// The paths `check` covers over `package` that changed, were added or were removed between `before` and `after`,
/// sorted by bytes, each once. The covered set is the one `covered_hash_over` hashes (`takes_in_with`, with the
/// check's pinning files and `ignore` and `also` rules), and a path counts as changed when its `entry_digest`
/// differs, so the list is empty exactly when the two hashes agree.
pub(crate) fn covered_changes(
    before: &[CoverEntry],
    after: &[CoverEntry],
    check: &Check,
    package: &[String],
) -> Vec<String> {
    let pins = pinning_files_for(check.runner.as_deref());
    let rules = check_cover_rules(check);
    let before = covered_digests(before, check, package, pins, &rules);
    let after = covered_digests(after, check, package, pins, &rules);
    let changed: BTreeSet<&str> =
        before.keys().chain(after.keys()).copied().filter(|path| before.get(path) != after.get(path)).collect();
    changed.into_iter().map(str::to_owned).collect()
}

/// Each covered entry's digest by its path.
fn covered_digests<'a>(
    entries: &'a [CoverEntry],
    check: &Check,
    package: &[String],
    pins: &[&str],
    rules: &CoverRules,
) -> BTreeMap<&'a str, String> {
    entries
        .iter()
        .filter(|entry| takes_in_with(&entry.path, check, package, pins, rules))
        .map(|entry| (entry.path.as_str(), entry_digest(entry)))
        .collect()
}
