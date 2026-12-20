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
    let Some(recent_codes) = recent_codes(codes, &groups) else {
        return Ok((BTreeSet::new(), BTreeSet::new()));
    };
    let recent = |key: &String| recent_codes.contains(key);
    let mut unused: BTreeSet<_> = codes.iter().map(|(key, _)| key).chain(groups.keys().copied())
        .filter(|key| !recent(key)).collect();
    let mut classified = BTreeMap::new();
    for (key, rows) in groups {
        classified.insert(key, (classify(&rows, &output)?, rows));
    }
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
            (!older && !r.forgotten && recent(key))
                || (!r.forgotten && (newest_failure || held.contains(&r.id) || live.contains(&r.id)))
        };
        if rows.iter().any(keep) {
            unused.remove(key);
            if status.disputed {
                continue;
            }
        }
        removed.extend(rows.iter().filter(|row| !keep(row)).map(|(r, _)| r.id.clone()));
    }
    Ok((removed, unused.into_iter().cloned().collect()))
}

struct GroupStatus {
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
    for (r, _) in rows {
        if r.forgotten || r.outcome == SKIPPED {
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
    let fails = other || unreadable;
    Ok(GroupStatus {
        has_result: pass || fails,
        fails,
        disputed: pass && other,
    })
}

fn recent_codes<'a>(
    codes: &'a [(String, i64)],
    groups: &BTreeMap<&String, Vec<(&StoredResult, bool)>>,
) -> Option<BTreeSet<&'a String>> {
    let times: BTreeMap<_, _> = codes.iter()
        .filter(|(key, _)| groups.get(key).is_none_or(|rows| rows.iter().any(|(_, older)| !older)))
        .map(|(key, time)| (key, *time)).collect();
    let result_times: BTreeMap<_, _> = times.iter()
        .filter(|&(&key, _)| groups.get(key).is_none_or(|rows| {
            rows.iter().any(|(r, older)| !older && r.outcome != SKIPPED)
        }))
        .map(|(&key, &time)| (key, time)).collect();
    let any_boundary = retention_boundary(times.values().copied())?;
    let result_boundary = retention_boundary(result_times.values().copied())?;
    Some(times.into_iter().filter_map(|(key, time)| {
        let boundary = if result_times.contains_key(key) { result_boundary } else { any_boundary };
        (time >= boundary).then_some(key)
    }).collect())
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
