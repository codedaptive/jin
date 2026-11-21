use std::collections::BTreeMap;

use super::{covered_entries, entry_digest, CoverEntry, CoverRules};

/// Each covered entry's path and its `entry_digest`.
pub fn file_digests(entries: &[CoverEntry], rules: &CoverRules) -> BTreeMap<String, String> {
    covered_entries(entries, rules).into_iter().map(|entry| (entry.path.clone(), entry_digest(entry))).collect()
}
