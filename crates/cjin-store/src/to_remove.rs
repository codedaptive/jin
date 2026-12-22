use crate::{KEPT_CODES, SKIPPED, StoredResult};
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
    let forgotten = || -> BTreeSet<String> {
        results.iter().filter(|r| r.forgotten).map(|r| r.id.clone()).collect()
    };
    let mut classified = BTreeMap::new();
    let Some(recent) = retention_boundary(times.values().copied())
        .map(|any_boundary| -> Result<_, E> {
            for (key, rows) in groups {
                classified.insert(key, (classify(&rows, &output)?, rows));
            }
            Ok(recent_codes(times, any_boundary, |key| {
                classified.get(key).is_none_or(|(status, _)| status.counts_for_retention)
            }))
        })
        .transpose()?
        .flatten()
    else {
        return Ok((forgotten(), BTreeSet::new()));
    };
    let mut unused: BTreeSet<_> = codes.iter().map(|(key, _)| key).chain(classified.keys().copied())
        .filter(|key| !recent.contains(key)).collect();
    let with_results = codes.iter().filter(|(key, _)| {
        classified.get(key).is_some_and(|(status, _)| status.has_result)
    });
    let latest = with_results.clone().map(|(_, time)| time).max();
    let newest: BTreeSet<_> = with_results.filter(|(_, time)| Some(time) == latest)
        .map(|(key, _)| key).collect();
    let mut removed = BTreeSet::new();
    for (key, (status, rows)) in classified {
        let newest_failure = status.fails && newest.contains(key);
        let keep = |(r, older): &(&StoredResult, bool)| {
            (!older && !r.forgotten && recent.contains(key))
                || (!r.forgotten && (newest_failure || held.contains(&r.id) || live.contains(&r.id)))
        };
        if rows.iter().any(keep) {
            unused.remove(key);
            if status.disputed {
                removed.extend(rows.iter().filter(|(r, _)| r.forgotten).map(|(r, _)| r.id.clone()));
                continue;
            }
        }
        removed.extend(rows.iter().filter(|row| !keep(row)).map(|(r, _)| r.id.clone()));
    }
    Ok((removed, unused.into_iter().cloned().collect()))
}

struct GroupStatus {
    counts_for_retention: bool,
    has_result: bool,
    fails: bool,
    disputed: bool,
}

fn classify<E>(
    rows: &[(&StoredResult, bool)],
    output: &impl Fn(&str) -> Result<Result<Option<String>, String>, E>,
) -> Result<GroupStatus, E> {
    let mut pass = false;
    let mut other = false;
    let mut unreadable = false;
    let mut counts_for_retention = false;
    for (r, older) in rows {
        match r.outcome.as_str() {
            SKIPPED => continue,
            "pass" => pass |= !r.forgotten,
            _ if r.forgotten && *older => continue,
            _ => match output(&r.id)? {
                Err(_) => unreadable |= !r.forgotten,
                Ok(text) => {
                    if cjin_rows::skip(&r.outcome, || Ok::<_, E>(text))? {
                        continue;
                    }
                    other |= !r.forgotten;
                }
            },
        }
        counts_for_retention |= !older;
    }
    let fails = other || unreadable;
    Ok(GroupStatus {
        counts_for_retention,
        has_result: pass || fails,
        fails,
        disputed: pass && other,
    })
}

fn recent_codes(
    times: BTreeMap<&String, i64>,
    any_boundary: i64,
    counts: impl Fn(&String) -> bool,
) -> Option<BTreeSet<&String>> {
    let (results, skips): (Vec<_>, Vec<_>) = times.into_iter().partition(|(key, _)| counts(key));
    retention_boundary(results.iter().map(|(_, time)| *time)).map(|result_boundary| {
        results.into_iter().filter(|(_, time)| *time >= result_boundary)
            .chain(skips.into_iter().filter(|(_, time)| *time >= any_boundary))
            .map(|(key, _)| key).collect()
    })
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
