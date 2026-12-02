use std::collections::BTreeMap;

use super::{entry_digest, file_digests_with, CoverEntry, CoverRules};

/// Each covered entry's path and its `entry_digest`.
pub fn file_digests(entries: &[CoverEntry], rules: &CoverRules) -> BTreeMap<String, String> {
    file_digests_with(&entries.iter().collect::<Vec<_>>(), rules, &entry_digest)
}
