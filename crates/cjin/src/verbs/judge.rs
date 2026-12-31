use super::judged::Judged;
use super::live_reads::live_reads;
use super::lost_reason::lost_reason;
use super::missing_unread::missing_unread;
use super::unread_reasons::unread_reasons;
use cjin_store::{counted, recorded_parts, Counted, Observation, Recorded, Registrations, StoredObservation};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

fn record(
    judged: &mut Judged<'_>, key: &str, counted: Counted<'_>, holding: bool,
) -> Vec<(String, String)> {
    match counted {
        Counted::Missing(pairs) => pairs,
        Counted::Skipped(_) => Vec::new(),
        Counted::Kept { kept, unread } => {
            if !kept.is_empty() && holding {
                judged.held.push(key.to_owned());
            }
            unread
        }
    }
}

fn live_unread<'a>(
    test: &str,
    judged: &mut Judged<'a>,
    key: &str,
    records: &'a [Recorded],
    live: &[&Observation],
    damaged: &[(String, String)],
    holding: bool,
    output: impl Fn(&str) -> Result<Option<String>, String>,
) -> Result<Vec<(String, String)>, String> {
    let (newest, older): (Vec<&'a Observation>, Vec<_>) = records.iter().filter_map(|record| match record {
        Recorded::Read(row) => Some(row),
        Recorded::Damaged(_) => None,
    }).partition(|row| live.contains(row));
    let mut unread = missing_unread(test, damaged, older, &output)?;
    let own = counted(test, newest.iter().copied(), &output)?;
    let missing = match &own {
        Counted::Missing(_) => true,
        Counted::Skipped(_) => !damaged.is_empty(),
        Counted::Kept { kept, .. } => kept.is_empty() && !damaged.is_empty(),
    };
    if holding && !missing {
        judged.pooled.extend(newest);
    }
    unread.extend(record(judged, key, own, holding));
    Ok(unread)
}

pub(super) fn judge<'a>(
    test: &str,
    regs: &Registrations,
    observations: &'a HashMap<(String, String), Vec<Recorded>>,
    mut holding: HashSet<String>,
    output: impl Fn(&str) -> Result<Option<String>, String>,
    observation_of: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<Judged<'a>, String> {
    let mut judged = Judged::default();
    let mut pairs = BTreeMap::new();
    for (key, _) in regs.missing.get(test).into_iter().flatten() {
        holding.remove(key);
        pairs.insert(key.as_str(), Vec::new());
    }
    let ours: BTreeMap<_, _> = observations.iter().filter(|((name, _), _)| name == test)
        .map(|((_, key), records)| (key, records)).collect();
    let mut histories = BTreeMap::new();
    for (key, records) in ours {
        let (readable, damaged) = recorded_parts(records);
        let live = live_reads(records);
        let unread = match &live {
            Some(live) => live_unread(test, &mut judged, key, records, live, &damaged, holding.contains(key), &output)?,
            None => missing_unread(test, &damaged, &readable, &output)?,
        };
        pairs.insert(key.as_str(), unread);
        histories.insert(key.as_str(), (readable, damaged, live.is_some()));
    }
    if let Some(unread) = regs.unread.get(test) {
        pairs.entry("").or_default().extend_from_slice(unread);
    }
    let keyless = pairs.remove_entry("");
    let mut keys = Vec::new();
    for (key, unread) in pairs.into_iter().chain(keyless) {
        let (readable, damaged, answers) = histories.remove(key).unwrap_or_default();
        let own = if answers { &unread } else { &damaged };
        let registration = lost_reason(regs, test, key, own, &readable, &output, &observation_of)?;
        keys.push((unread, registration));
    }
    let ids = RefCell::new(BTreeSet::new());
    let mut reasons = unread_reasons(&keys, |id| {
        let row = observation_of(id);
        if !matches!(row, Ok(None)) {
            ids.borrow_mut().insert(id.to_owned());
        }
        row
    }, |groups| groups.concat())?;
    reasons.retain(|reason| !reason.is_empty());
    judged.reasons = reasons.join("; ");
    judged.ids = ids.into_inner().into_iter().collect();
    Ok(judged)
}
