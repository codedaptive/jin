use std::collections::BTreeMap;

use super::{covered_entry_refs, CoverEntry, CoverRules};

/// `file_digests` over borrowed entries, each covered entry's digest taken from `digest`: `entry_digest`, or a cache
/// of it by path, so each covered path's digest is computed once, whatever the number of checks that cover it.
pub(crate) fn file_digests_with<'a>(
    entries: &[&'a CoverEntry],
    rules: &CoverRules,
    digest: &dyn Fn(&'a CoverEntry) -> String,
) -> BTreeMap<String, String> {
    covered_entry_refs(entries, rules).into_iter().map(|entry| (entry.path.clone(), digest(entry))).collect()
}
