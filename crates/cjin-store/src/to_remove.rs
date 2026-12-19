use crate::{KEPT_CODES, SKIPPED};
use std::collections::{BTreeMap, BTreeSet};

pub fn to_remove(
    codes: &[(String, i64)],
    results: &[(String, String, String, bool)],
    held: &BTreeSet<String>,
) -> (BTreeSet<String>, BTreeSet<String>) {
    let times: BTreeMap<_, _> = codes.iter().map(|(key, time)| (key, *time)).collect();
    let mut newest: Vec<_> = times.values().copied().collect();
    newest.sort_unstable_by(|a, b| b.cmp(a));
    if newest.len() >= 2 && newest[0] == newest[1] {
        return (BTreeSet::new(), BTreeSet::new());
    }
    let boundary = newest.get(KEPT_CODES - 1).copied().unwrap_or(i64::MIN);
    let mut kept: BTreeSet<_> = times.iter()
        .filter_map(|(&key, &time)| (time >= boundary).then_some(key))
        .collect();
    let mut passes = BTreeSet::new();
    let mut others = BTreeSet::new();
    for (_, key, outcome, _) in results.iter().filter(|row| !row.3) {
        if outcome == "pass" {
            passes.insert(key);
        } else if outcome != SKIPPED {
            others.insert(key);
        }
    }
    kept.extend(passes.intersection(&others).copied());
    let last_pass = passes.iter().filter_map(|key| times.get(*key)).max();
    let mut unused: BTreeSet<_> = times.keys().copied()
        .chain(results.iter().map(|(_, key, _, _)| key))
        .filter(|key| !kept.contains(*key))
        .collect();
    let mut removed = BTreeSet::new();
    for (id, key, outcome, forgotten) in results {
        if kept.contains(key) || held.contains(id) || unresolved(outcome, *forgotten, times.get(key), last_pass) {
            unused.remove(key);
        } else {
            removed.insert(id.clone());
        }
    }
    (removed, unused.into_iter().cloned().collect())
}

fn unresolved(outcome: &str, forgotten: bool, time: Option<&i64>, last_pass: Option<&i64>) -> bool {
    match outcome {
        "pass" | SKIPPED => false,
        "fail" => !forgotten && !matches!((time, last_pass), (Some(t), Some(p)) if p > t),
        _ => !forgotten,
    }
}

#[cfg(test)]
#[path = "to_remove_tests.rs"]
mod tests;
