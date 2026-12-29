use crate::removal::code_times::code_times;
use crate::flag_unknown;
use crate::removal::group_status::GroupStatus;
use crate::removal::kept_failures::kept_failures;
use crate::removal::settled_removals::settled_removals;
use crate::removal::unread_disputes::unread_disputes;
use crate::{KEPT_CODES, RecordTime, RemovalJudge, RunnerKinds, Standing, StoredResult};
use std::collections::{BTreeMap, BTreeSet};

type Classified<'a> = BTreeMap<&'a String, (GroupStatus, Vec<(&'a StoredResult, bool)>)>;

pub fn to_remove<E>(
    judge: RemovalJudge<'_>,
    name: &str,
    codes: &[(String, RecordTime)],
    results: &[StoredResult],
    standing: Standing<'_>,
    output: impl Fn(i64) -> Result<Result<Option<String>, String>, E>,
) -> Result<(BTreeSet<i64>, BTreeSet<String>, BTreeSet<i64>), E> {
    let groups = grouped(results, judge.current);
    let unknown: Vec<_> = results.iter().filter(|r| flag_unknown(r)).collect();
    let times = code_times(codes, &groups, &unknown);
    let mut classified = Classified::new();
    for (key, rows) in groups {
        classified.insert(key, (GroupStatus::of(judge.kinds, name, &rows, &output)?, rows));
    }
    let mut disputes = unread_disputes(judge.kinds, name, results, &output)?;
    disputes.extend(classified.iter().filter(|(_, (status, _))| status.disputed).map(|(key, _)| *key));
    let recent = retention_boundary(times.values().copied()).and_then(|any_boundary| {
        recent_codes(times, any_boundary, |key| {
            classified.get(key).is_none_or(|(status, _)| status.counts_for_retention)
        })
    });
    let stands = |r: &StoredResult| {
        standing.open.contains(&r.id) || (!r.forgotten && (standing.held.contains(&r.id) || standing.live.contains(&r.id)))
    };
    let (removed, unused): (BTreeSet<*const StoredResult>, _) = match recent {
        None => (
            results.iter().filter(|r| r.forgotten && !standing.open.contains(&r.id)).map(std::ptr::from_ref).collect(),
            BTreeSet::new(),
        ),
        Some(recent) => {
            let failures = kept_failures(judge.kinds, name, results, &disputes, &output)?;
            let removed = settled_removals(results, &expired(&classified, &recent), &disputes, |r| {
                stands(r) || failures.contains(&std::ptr::from_ref(r))
            });
            let unused = unused(codes, results, &recent, &removed);
            (removed, unused)
        }
    };
    let failing = still_failing(judge.kinds, name, &classified, &disputes, &removed, &output)?;
    let (gone, left): (Vec<_>, Vec<_>) = results.iter().partition(|r| removed.contains(&std::ptr::from_ref(*r)));
    let kept: Vec<_> = left.into_iter().filter(|r| r.unread.is_none()).collect();
    let unreadable: BTreeSet<_> = codes.iter().filter(|(_, time)| *time == RecordTime::Unreadable)
        .map(|(key, _)| key).collect();
    let emptied = crate::removal::emptied::emptied(&kept, &failing, |r| {
        if unreadable.contains(&r.key) { RecordTime::Unreadable } else { r.time }
    });
    Ok((gone.into_iter().map(|r| r.serial).collect(), unused, emptied))
}

fn grouped<'a>(
    results: &'a [StoredResult],
    current: &BTreeMap<(String, String), i64>,
) -> BTreeMap<&'a String, Vec<(&'a StoredResult, bool)>> {
    let mut groups = BTreeMap::new();
    for result in results.iter().filter(|r| r.unread.is_none()) {
        let older = result.made.as_ref().is_some_and(|(key, first)| {
            current.get(key).is_some_and(|order| first < order)
        });
        groups.entry(&result.key).or_insert_with(Vec::new).push((result, older));
    }
    groups
}

fn expired<'a>(classified: &Classified<'a>, recent: &BTreeSet<&String>) -> Vec<&'a StoredResult> {
    classified.iter().flat_map(|(key, (_, rows))| {
        rows.iter().filter(move |(r, older)| *older || r.forgotten || !recent.contains(*key)).map(|(r, _)| *r)
    }).collect()
}

fn unused(
    codes: &[(String, RecordTime)],
    results: &[StoredResult],
    recent: &BTreeSet<&String>,
    removed: &BTreeSet<*const StoredResult>,
) -> BTreeSet<String> {
    let used: BTreeSet<_> = results.iter().filter(|r| !removed.contains(&std::ptr::from_ref(*r))).map(|r| &r.key)
        .chain(recent.iter().copied()).collect();
    codes.iter().map(|(key, _)| key).chain(results.iter().map(|r| &r.key))
        .filter(|key| !key.is_empty() && !used.contains(key)).cloned().collect()
}

fn still_failing<'a, E>(
    kinds: &RunnerKinds,
    name: &str,
    classified: &Classified<'a>,
    disputes: &BTreeSet<&String>,
    removed: &BTreeSet<*const StoredResult>,
    output: &impl Fn(i64) -> Result<Result<Option<String>, String>, E>,
) -> Result<BTreeSet<&'a String>, E> {
    let mut failing = BTreeSet::new();
    for (&key, (status, rows)) in classified {
        if !status.fails && !disputes.contains(key) {
            continue;
        }
        let left: Vec<_> = rows.iter().filter(|(r, _)| !removed.contains(&std::ptr::from_ref(*r))).copied().collect();
        if disputes.contains(key) || GroupStatus::of(kinds, name, &left, output)?.fails {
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
