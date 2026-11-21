use std::collections::{BTreeMap, BTreeSet};

/// The first difference between two snapshots, in path order: "added <path>" (only in `b`), "removed <path>" (only
/// in `a`) or "changed <path>" (other bytes); None when they are the same.
pub fn snapshot_diff(a: &BTreeMap<String, Vec<u8>>, b: &BTreeMap<String, Vec<u8>>) -> Option<String> {
    let paths: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    paths.into_iter().find_map(|path| match (a.get(path), b.get(path)) {
        (None, Some(_)) => Some(format!("added {path}")),
        (Some(_), None) => Some(format!("removed {path}")),
        (Some(x), Some(y)) if x != y => Some(format!("changed {path}")),
        _ => None,
    })
}
