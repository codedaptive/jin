use super::judged::Judged;
use super::lost_reason::lost_reason;
use super::missing_unread::missing_unread;
use super::newest_reads::newest_reads;
use super::unread_reasons::unread_reasons;
use cjin_procedure::recorded_parts;
use cjin_store::{counted, Counted, Observation, Recorded, Registrations, StoredObservation};
use std::collections::{BTreeMap, HashMap, HashSet};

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
    judged: &mut Judged<'a>,
    key: &str,
    records: &'a [Recorded],
    live: &[Observation],
    damaged: &[(String, String)],
    holding: bool,
    output: impl Fn(&str) -> Result<Option<String>, String>,
) -> Result<Vec<(String, String)>, String> {
    let (newest, older): (Vec<&'a Observation>, Vec<_>) = records.iter().filter_map(|record| match record {
        Recorded::Read(row) => Some(row),
        Recorded::Damaged(_) => None,
    }).partition(|row| live.contains(row));
    let mut unread = missing_unread(damaged, older, &output)?;
    let own = counted(newest.iter().copied(), &output)?;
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
        let live = newest_reads(records, readable.clone());
        let unread = match &live {
            Some(live) => live_unread(&mut judged, key, records, live, &damaged, holding.contains(key), &output)?,
            None => missing_unread(&damaged, &readable, &output)?,
        };
        pairs.insert(key.as_str(), unread);
        histories.insert(key.as_str(), (readable, damaged, live.is_some()));
    }
    if let Some(unread) = regs.unread.get(test) {
        pairs.entry("").or_default().extend_from_slice(unread);
    }
    let keyless = pairs.remove_entry("");
    let mut names = Vec::new();
    let mut keys = Vec::new();
    for (key, unread) in pairs.into_iter().chain(keyless) {
        let (readable, damaged, answers) = histories.remove(key).unwrap_or_default();
        let own = if answers { &unread } else { &damaged };
        let registration = lost_reason(regs, test, key, own, &readable, &output, &observation_of)?;
        names.push(key);
        keys.push((unread, registration));
    }
    for (key, reasons) in names.into_iter().zip(unread_reasons(&keys, &observation_of)?) {
        if !reasons.is_empty() {
            judged.unreadable.insert(key.into(), reasons);
        }
    }
    Ok(judged)
}
