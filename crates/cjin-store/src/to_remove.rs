use crate::{KEPT_CODES, SKIPPED};
use std::collections::{BTreeMap, BTreeSet};

pub fn to_remove<E>(
    codes: &[(String, i64)],
    results: &[(String, String, String, bool)],
    held: &BTreeSet<String>,
    output: impl Fn(&str) -> Result<Option<String>, E>,
) -> Result<(BTreeSet<String>, BTreeSet<String>), E> {
    let times: BTreeMap<_, _> = codes.iter().map(|(key, time)| (key, *time)).collect();
    let Some(boundary) = retention_boundary(times.values().copied()) else {
        return Ok((BTreeSet::new(), BTreeSet::new()));
    };
    let mut effective = Vec::with_capacity(results.len());
    for (id, key, outcome, forgotten) in results {
        let outcome = if cjin_rows::skip(outcome, || output(id))? { SKIPPED } else { outcome.as_str() };
        effective.push((id, key, outcome, *forgotten));
    }
    let mut kept: BTreeSet<_> = times.iter()
        .filter_map(|(&key, &time)| (time >= boundary).then_some(key))
        .collect();
    let mut passes = BTreeSet::new();
    let mut others = BTreeSet::new();
    for &(_, key, outcome, _) in effective.iter().filter(|row| !row.3) {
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
    for (id, key, outcome, forgotten) in effective {
        if kept.contains(key) || held.contains(id) || unresolved(outcome, forgotten, times.get(key), last_pass) {
            unused.remove(key);
        } else {
            removed.insert(id.clone());
        }
    }
    Ok((removed, unused.into_iter().cloned().collect()))
}

fn retention_boundary(times: impl Iterator<Item = i64>) -> Option<i64> {
    let mut newest: Vec<_> = times.collect();
    newest.sort_unstable_by(|a, b| b.cmp(a));
    if newest.len() >= 2 && newest[0] == newest[1] {
        return None;
    }
    Some(newest.get(KEPT_CODES - 1).copied().unwrap_or(i64::MIN))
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
