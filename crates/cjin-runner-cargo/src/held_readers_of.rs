use super::root_untracked_reachable::root_untracked_reachable;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn held_readers_of(
    index: usize, edges: &[BTreeSet<usize>], seen: &[BTreeMap<String, String>],
) -> BTreeMap<String, String> {
    let mut readers = BTreeMap::new();
    for i in root_untracked_reachable([index], edges) {
        for (file, reader) in &seen[i] {
            readers.entry(file.clone()).or_insert_with(|| reader.clone());
        }
    }
    readers
}
