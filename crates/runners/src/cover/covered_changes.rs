//! `covered_changes`: the covered paths that differ between a run's before and after reads of its folder.

use std::collections::{BTreeMap, BTreeSet};

use checks::Check;
use receipts::{entry_digest, CoverEntry};

use super::covered_entries_for;

/// The paths `check` covers over `package` that changed, were added or were removed between `before` and `after`,
/// sorted by bytes, each once. Both this and `covered_hash_over` select the covered set with `covered_entries_for`,
/// and a path counts as changed when its `entry_digest` differs, so the list is empty exactly when the two hashes
/// agree.
pub(crate) fn covered_changes(
    before: &[CoverEntry],
    after: &[CoverEntry],
    check: &Check,
    package: &[String],
) -> Vec<String> {
    let digests = |entries| -> BTreeMap<&str, String> {
        covered_entries_for(entries, check, package).1.into_iter().map(|e| (e.path.as_str(), entry_digest(e))).collect()
    };
    let before = digests(before);
    let after = digests(after);
    let changed: BTreeSet<&str> =
        before.keys().chain(after.keys()).copied().filter(|path| before.get(path) != after.get(path)).collect();
    changed.into_iter().map(str::to_owned).collect()
}
