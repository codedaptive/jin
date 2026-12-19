use crate::{KEPT_CODES, StoredResult};
use std::collections::{BTreeMap, BTreeSet};

pub fn to_remove<E>(
    codes: &[(String, i64)],
    results: &[StoredResult],
    current: &BTreeMap<String, i64>,
    held: &BTreeSet<String>,
    live: &BTreeSet<String>,
    output: impl Fn(&str) -> Result<Result<Option<String>, String>, E>,
) -> Result<(BTreeSet<String>, BTreeSet<String>), E> {
    let mut groups = BTreeMap::new();
    for result in results {
        let older = result.made.as_ref().is_some_and(|(runner, first)| {
            current.get(runner).is_some_and(|order| first < order)
        });
        groups.entry(&result.key).or_insert_with(Vec::new).push((result, older));
    }
    let times: BTreeMap<_, _> = codes.iter()
        .filter(|(key, _)| groups.get(key).is_none_or(|rows| rows.iter().any(|(_, older)| !older)))
        .map(|(key, time)| (key, *time)).collect();
    let Some(boundary) = retention_boundary(times.values().copied()) else {
        return Ok((BTreeSet::new(), BTreeSet::new()));
    };
    let recent = |key: &String| times.get(key).is_some_and(|time| *time >= boundary);
    let mut unused: BTreeSet<_> = codes.iter().map(|(key, _)| key).chain(groups.keys().copied())
        .filter(|key| !recent(key)).collect();
    let latest = codes.iter().map(|(_, time)| time).max();
    let newest: BTreeSet<_> = codes.iter().filter(|(_, time)| Some(time) == latest)
        .map(|(key, _)| key).collect();
    let mut removed = BTreeSet::new();
    for (key, rows) in groups {
        let (disputed, fails) = classify(&rows, &output)?;
        let newest_failure = fails && newest.contains(key);
        let keep = |(r, older): &(&StoredResult, bool)| {
            (!older && recent(key))
                || (!r.forgotten && (newest_failure || held.contains(&r.id) || live.contains(&r.id)))
        };
        if rows.iter().any(keep) {
            unused.remove(key);
            if disputed {
                continue;
            }
        }
        removed.extend(rows.iter().filter(|row| !keep(row)).map(|(r, _)| r.id.clone()));
    }
    Ok((removed, unused.into_iter().cloned().collect()))
}

fn classify<E>(
    rows: &[(&StoredResult, bool)],
    output: &impl Fn(&str) -> Result<Result<Option<String>, String>, E>,
) -> Result<(bool, bool), E> {
    let mut pass = false;
    let mut other = false;
    let mut unreadable = false;
    for (r, _) in rows {
        if r.forgotten {
            continue;
        }
        if r.outcome == "pass" {
            pass = true;
            continue;
        }
        let Ok(text) = output(&r.id)? else {
            unreadable = true;
            continue;
        };
        if !cjin_rows::skip(&r.outcome, || Ok::<_, E>(text))? {
            other = true;
        }
    }
    Ok((pass && other, other || unreadable))
}

fn retention_boundary(times: impl Iterator<Item = i64>) -> Option<i64> {
    let mut newest: Vec<_> = times.collect();
    newest.sort_unstable_by(|a, b| b.cmp(a));
    if newest.len() >= 2 && newest[0] == newest[1] {
        return None;
    }
    Some(newest.get(KEPT_CODES - 1).copied().unwrap_or(i64::MIN))
}

#[cfg(test)]
#[path = "to_remove_tests.rs"]
mod tests;
