use crate::code_times::code_times;
use crate::flag_unknown::flag_unknown;
use crate::group_status::GroupStatus;
use crate::joins_dispute::joins_dispute;
use crate::kept_failures::kept_failures;
use crate::unread_disputes::unread_disputes;
use crate::unread_to_remove::unread_to_remove;
use crate::{KEPT_CODES, RecordTime, StoredResult};
use std::collections::{BTreeMap, BTreeSet};

type Classified<'a> = BTreeMap<&'a String, (GroupStatus, Vec<(&'a StoredResult, bool)>)>;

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
    for result in results.iter().filter(|r| r.unread.is_none()) {
        let older = result.made.as_ref().is_some_and(|(key, first)| {
            current.get(key).is_some_and(|order| first < order)
        });
        groups.entry(&result.key).or_insert_with(Vec::new).push((result, older));
    }
    let unknown: Vec<_> = results.iter().filter(|r| flag_unknown(r)).collect();
    let times = code_times(codes, &groups, &unknown);
    let mut classified = Classified::new();
    for (key, rows) in groups {
        classified.insert(key, (GroupStatus::of(&rows, &output)?, rows));
    }
    let mut disputes = unread_disputes(results, &output)?;
    disputes.extend(classified.iter().filter(|(_, (status, _))| status.disputed).map(|(key, _)| *key));
    let recent = retention_boundary(times.values().copied()).and_then(|any_boundary| {
        recent_codes(times, any_boundary, |key| {
            classified.get(key).is_none_or(|(status, _)| status.counts_for_retention)
        })
    });
    let standing = |r: &StoredResult| {
        open.contains(&r.id) || (!r.forgotten && (held.contains(&r.id) || live.contains(&r.id)))
    };
    let (removed, unused) = match recent {
        None => (
            results.iter().filter(|r| r.forgotten && !open.contains(&r.id)).map(|r| r.id.clone()).collect(),
            BTreeSet::new(),
        ),
        Some(recent) => {
            let failures = kept_failures(results, &disputes, &output)?;
            let mut whole: BTreeSet<&String> = BTreeSet::new();
            let removed = loop {
                let chosen = |r: &StoredResult| {
                    standing(r) || failures.contains(&r.id) || (whole.contains(&r.key) && joins_dispute(r))
                };
                let mut removed = expired(&classified, &recent, chosen);
                removed.extend(unread_to_remove(results, &removed, chosen));
                let kept: BTreeSet<_> = results.iter().filter(|r| joins_dispute(r) && !removed.contains(&r.id))
                    .map(|r| &r.key).filter(|key| disputes.contains(*key)).collect();
                if kept == whole {
                    break removed;
                }
                whole = kept;
            };
            let used: BTreeSet<_> = results.iter().filter(|r| !removed.contains(&r.id)).map(|r| &r.key)
                .chain(recent).collect();
            let unused = codes.iter().map(|(key, _)| key).chain(results.iter().map(|r| &r.key))
                .filter(|key| !key.is_empty() && !used.contains(key)).cloned().collect();
            (removed, unused)
        }
    };
    let failing = still_failing(&classified, &disputes, &removed, &output)?;
    let kept: Vec<_> = results.iter().filter(|r| r.unread.is_none() && !removed.contains(&r.id)).collect();
    let unreadable: BTreeSet<_> = codes.iter().filter(|(_, time)| *time == RecordTime::Unreadable)
        .map(|(key, _)| key).collect();
    let emptied = crate::emptied::emptied(&kept, &failing, |r| {
        if unreadable.contains(&r.key) { RecordTime::Unreadable } else { r.time }
    });
    Ok((removed, unused, emptied))
}

fn expired(
    classified: &Classified,
    recent: &BTreeSet<&String>,
    chosen: impl Fn(&StoredResult) -> bool,
) -> BTreeSet<String> {
    let mut removed = BTreeSet::new();
    for (&key, (_, rows)) in classified {
        removed.extend(rows.iter()
            .filter(|(r, older)| (*older || r.forgotten || !recent.contains(key)) && !chosen(r))
            .map(|(r, _)| r.id.clone()));
    }
    removed
}

fn still_failing<'a, E>(
    classified: &Classified<'a>,
    disputes: &BTreeSet<&String>,
    removed: &BTreeSet<String>,
    output: &impl Fn(&str) -> Result<Result<Option<String>, String>, E>,
) -> Result<BTreeSet<&'a String>, E> {
    let mut failing = BTreeSet::new();
    for (&key, (status, rows)) in classified {
        if !status.fails && !disputes.contains(key) {
            continue;
        }
        let left: Vec<_> = rows.iter().filter(|(r, _)| !removed.contains(&r.id)).copied().collect();
        if disputes.contains(key) || GroupStatus::of(&left, output)?.fails {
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
