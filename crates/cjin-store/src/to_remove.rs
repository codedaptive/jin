use crate::group_status::GroupStatus;
use crate::{KEPT_CODES, RecordTime, StoredResult};
use std::collections::{BTreeMap, BTreeSet};

pub fn to_remove<E>(
    codes: &[(String, RecordTime)],
    results: &[StoredResult],
    current: &BTreeMap<(String, String), i64>,
    held: &BTreeSet<String>,
    live: &BTreeSet<String>,
    open: &BTreeSet<String>,
    output: impl Fn(&str) -> Result<Result<Option<String>, String>, E>,
) -> Result<(BTreeSet<String>, BTreeSet<String>, BTreeSet<String>), E> {
    let mut groups = BTreeMap::new();
    for result in results {
        let older = result.made.as_ref().is_some_and(|(key, first)| {
            current.get(key).is_some_and(|order| first < order)
        });
        groups.entry(&result.key).or_insert_with(Vec::new).push((result, older));
    }
    let times: BTreeMap<_, _> = codes.iter()
        .filter(|(key, _)| groups.get(key).is_none_or(|rows| rows.iter().any(|(_, older)| !older)))
        .map(|(key, time)| (key, *time)).collect();
    let mut classified = BTreeMap::new();
    for (key, rows) in groups {
        classified.insert(key, (GroupStatus::of(&rows, &output)?, rows));
    }
    let recent = retention_boundary(times.values().copied()).and_then(|any_boundary| {
        recent_codes(times, any_boundary, |key| {
            classified.get(key).is_none_or(|(status, _)| status.counts_for_retention)
        })
    });
    let (removed, unused) = match recent {
        None => (
            results.iter().filter(|r| r.forgotten && !open.contains(&r.id)).map(|r| r.id.clone()).collect(),
            BTreeSet::new(),
        ),
        Some(recent) => expired(codes, &classified, &recent, held, live, open),
    };
    let failing = still_failing(&classified, &removed, &output)?;
    let kept: Vec<_> = results.iter().filter(|r| !removed.contains(&r.id)).collect();
    let emptied = crate::emptied::emptied(&kept, &failing);
    Ok((removed, unused, emptied))
}

fn expired(
    codes: &[(String, RecordTime)],
    classified: &BTreeMap<&String, (GroupStatus, Vec<(&StoredResult, bool)>)>,
    recent: &BTreeSet<&String>,
    held: &BTreeSet<String>,
    live: &BTreeSet<String>,
    open: &BTreeSet<String>,
) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut unused: BTreeSet<_> = codes.iter().map(|(key, _)| key).chain(classified.keys().copied())
        .filter(|key| !recent.contains(key)).collect();
    let with_results = codes.iter().filter(|(key, _)| {
        classified.get(key).is_some_and(|(status, _)| status.has_result)
    });
    let latest = with_results.clone().map(|(_, time)| time).max();
    let newest: BTreeSet<_> = with_results.filter(|(_, time)| Some(time) == latest)
        .map(|(key, _)| key).collect();
    let mut removed = BTreeSet::new();
    for (&key, (status, rows)) in classified {
        let newest_failure = status.fails && newest.contains(key);
        let keep = |(r, older): &(&StoredResult, bool)| {
            (!older && !r.forgotten && recent.contains(key))
                || (!r.forgotten && (newest_failure || held.contains(&r.id) || live.contains(&r.id)))
                || open.contains(&r.id)
        };
        if rows.iter().any(keep) {
            unused.remove(key);
            if status.disputed {
                removed.extend(rows.iter().filter(|(r, _)| r.forgotten && !open.contains(&r.id))
                    .map(|(r, _)| r.id.clone()));
                continue;
            }
        }
        removed.extend(rows.iter().filter(|row| !keep(row)).map(|(r, _)| r.id.clone()));
    }
    (removed, unused.into_iter().cloned().collect())
}

fn still_failing<'a, E>(
    classified: &BTreeMap<&'a String, (GroupStatus, Vec<(&StoredResult, bool)>)>,
    removed: &BTreeSet<String>,
    output: &impl Fn(&str) -> Result<Result<Option<String>, String>, E>,
) -> Result<BTreeSet<&'a String>, E> {
    let mut failing = BTreeSet::new();
    for (&key, (status, rows)) in classified.iter().filter(|(_, (status, _))| status.fails) {
        let left: Vec<_> = rows.iter().filter(|(r, _)| !removed.contains(&r.id)).copied().collect();
        if status.disputed || GroupStatus::of(&left, output)?.fails {
            failing.insert(key);
        }
    }
    Ok(failing)
}

fn recent_codes(
    times: BTreeMap<&String, RecordTime>,
    any_boundary: RecordTime,
    counts: impl Fn(&String) -> bool,
) -> Option<BTreeSet<&String>> {
    let (results, skips): (Vec<_>, Vec<_>) = times.into_iter().partition(|(key, _)| counts(key));
    retention_boundary(results.iter().map(|(_, time)| *time)).map(|result_boundary| {
        results.into_iter().filter(|(_, time)| *time >= result_boundary)
            .chain(skips.into_iter().filter(|(_, time)| *time >= any_boundary))
            .map(|(key, _)| key).collect()
    })
}

fn retention_boundary(times: impl Iterator<Item = RecordTime>) -> Option<RecordTime> {
    let mut newest: Vec<_> = times.collect();
    newest.sort_unstable_by(|a, b| b.cmp(a));
    if newest.len() >= 2 && newest[0] == newest[1] && newest[0] != RecordTime::Unreadable {
        return None;
    }
    Some(newest.get(KEPT_CODES - 1).copied().unwrap_or(RecordTime::At(i64::MIN)))
}

#[cfg(test)]
#[path = "to_remove_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "to_remove_unreadable_tests.rs"]
mod unreadable_tests;
