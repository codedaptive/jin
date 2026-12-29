use crate::{made_missing, RecordTime};
use std::cmp::Reverse;
use std::collections::BTreeMap;

type Unreadable = (Option<RecordTime>, Reverse<String>, String);

pub fn missing_keys(records: impl IntoIterator<Item = (String, Option<RecordTime>, Option<String>)>) -> BTreeMap<String, String> {
    let mut newest: BTreeMap<String, Option<RecordTime>> = BTreeMap::new();
    let mut own: BTreeMap<String, (Option<RecordTime>, String)> = BTreeMap::new();
    let mut cutoff: Option<Unreadable> = None;
    for (key, time, reason) in records {
        if let Some(reason) = reason {
            let record = (time, Reverse(key.clone()), reason.clone());
            if time.is_some() && cutoff.as_ref().is_none_or(|best| record > *best) {
                cutoff = Some(record);
            }
            if own.get(&key).is_none_or(|(best, _)| time > *best) {
                own.insert(key.clone(), (time, reason));
            }
        }
        let slot = newest.entry(key).or_insert(None);
        *slot = (*slot).max(time);
    }
    newest.into_iter().filter_map(|(key, time)| {
        let reason = own.remove(&key).map(|(_, reason)| reason).or_else(|| {
            let (at, _, reason) = cutoff.as_ref()?;
            made_missing(time, *at).then(|| reason.clone())
        })?;
        Some((key, reason))
    }).collect()
}

#[cfg(test)]
#[path = "missing_keys_tests.rs"]
mod tests;
