use crate::{flag_unknown, made_missing, StoredResult};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn unread_to_remove(
    results: &[StoredResult],
    removed: &BTreeSet<*const StoredResult>,
    chosen: impl Fn(&StoredResult) -> bool,
) -> BTreeSet<*const StoredResult> {
    let surviving = |r: &&StoredResult| !r.forgotten && !removed.contains(&std::ptr::from_ref(*r));
    let latest = results.iter().filter(|r| surviving(r) && (!flag_unknown(r) || chosen(r))).map(|r| r.time).max();
    let mut newest = BTreeMap::new();
    for r in results.iter().filter(|r| surviving(r) && (r.unread.is_none() || (flag_unknown(r) && chosen(r)))) {
        let time = newest.entry(&r.key).or_insert(r.time);
        *time = r.time.max(*time);
    }
    for r in results.iter().filter(|r| surviving(r) && r.unread.is_some() && !flag_unknown(r)) {
        if let Some(time) = newest.get_mut(&r.key) {
            *time = r.time.max(*time);
        }
    }
    let hides = |r: &StoredResult| newest.iter().any(|(key, time)| {
        made_missing(latest, Some(r.time))
            || ((r.key.is_empty() || r.key == **key) && made_missing(Some(*time), Some(r.time)))
    });
    results.iter()
        .filter(|r| r.unread.is_some() && !chosen(r) && !hides(r))
        .map(std::ptr::from_ref).collect()
}

#[cfg(test)]
#[path = "unread_to_remove_tests.rs"]
mod tests;
