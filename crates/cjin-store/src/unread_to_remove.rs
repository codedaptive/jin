use crate::{made_missing, StoredResult};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn unread_to_remove(
    results: &[StoredResult],
    removed: &BTreeSet<String>,
    standing: impl Fn(&StoredResult) -> bool,
) -> BTreeSet<String> {
    let mut newest = BTreeMap::new();
    for r in results.iter().filter(|r| r.unread.is_none() && !r.forgotten && !removed.contains(&r.id)) {
        let time = newest.entry(&r.key).or_insert(r.time);
        *time = r.time.max(*time);
    }
    for r in results.iter().filter(|r| r.unread.is_some() && !r.forgotten) {
        if let Some(time) = newest.get_mut(&r.key) {
            *time = r.time.max(*time);
        }
    }
    let hides = |r: &StoredResult| newest.iter().any(|(key, time)| {
        (r.key.is_empty() || r.key == **key) && made_missing(Some(*time), Some(r.time))
    });
    results.iter()
        .filter(|r| r.unread.is_some() && !standing(r) && (r.forgotten || !hides(r)))
        .map(|r| r.id.clone()).collect()
}

#[cfg(test)]
#[path = "unread_to_remove_tests.rs"]
mod tests;
