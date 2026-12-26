use super::judged::Judged;
use super::lost_reason::lost_reason;
use super::missing_unread::missing_unread;
use super::unread_reasons::unread_reasons;
use cjin_store::{counted, Counted, Observed, Registrations, StoredObservation};
use std::collections::{BTreeMap, HashMap, HashSet};

fn record<'a>(
    judged: &mut Judged<'a>, key: &str, counted: Counted<'a>, holding: bool,
) -> Vec<(String, String)> {
    match counted {
        Counted::Missing(pairs) => pairs,
        Counted::Skipped(_) => Vec::new(),
        Counted::Kept { kept, unread } => {
            if !kept.is_empty() && holding {
                judged.kept.extend(kept);
                judged.held.push(key.to_owned());
            }
            unread
        }
    }
}

pub(super) fn judge<'a>(
    test: &str,
    regs: &Registrations,
    observations: &'a HashMap<(String, String), Observed>,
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
        .map(|((_, key), seen)| (key, seen)).collect();
    for (key, seen) in ours {
        let unread = match seen {
            Observed::Missing(history) => missing_unread(history, &output)?,
            Observed::Read(rows) => record(&mut judged, key, counted(rows, &output)?, holding.contains(key)),
        };
        pairs.insert(key.as_str(), unread);
    }
    if let Some(unread) = regs.unread.get(test) {
        pairs.entry("").or_default().extend_from_slice(unread);
    }
    let keyless = pairs.remove_entry("");
    let mut names = Vec::new();
    let mut keys = Vec::new();
    for (key, unread) in pairs.into_iter().chain(keyless) {
        let (own, readable): (&[_], &[_]) = match observations.get(&(test.to_owned(), key.to_owned())) {
            Some(Observed::Missing(history)) => (&history.unread, &history.readable),
            Some(Observed::Read(rows)) => (&unread, rows),
            None => (&[], &[]),
        };
        let registration = lost_reason(regs, test, key, own, readable, &output, &observation_of)?
            .map(|(id, reason)| (id, reason.to_owned()));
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
