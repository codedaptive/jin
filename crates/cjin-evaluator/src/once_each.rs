use super::reached::Reached;
use std::collections::HashMap;

pub(super) fn once_each(candidates: impl IntoIterator<Item = Reached>) -> Vec<String> {
    let mut best = HashMap::new();
    for Reached { name, links, key } in candidates {
        let name = name.to_string_lossy().into_owned();
        let rank = (links, name.len(), name);
        if best.get(&key).is_none_or(|current| &rank < current) {
            best.insert(key, rank);
        }
    }
    let mut names: Vec<_> = best.into_values().map(|(_, _, name)| name).collect();
    names.sort_unstable();
    names.dedup();
    names
}

#[cfg(test)]
#[path = "once_each_tests.rs"]
mod once_each_tests;
