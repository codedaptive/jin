use cjin_store::{missing_keys, RecordTime, Registrations, UNREADABLE_INPUTS};
use std::collections::HashSet;

pub(crate) fn record_missing(
    out: &mut Registrations, test: &str, gone: HashSet<(String, String)>,
    mut records: Vec<(String, Option<RecordTime>, Option<String>)>, cleared: &HashSet<String>,
) {
    for (_, key) in &gone {
        out.unreadable_inputs.entry(test.into()).or_default().insert(key.clone());
    }
    records.extend(gone.into_iter().map(|(_, key)| (key, None, Some(UNREADABLE_INPUTS.into()))));
    records.extend(out.by_test.get(test).into_iter().flat_map(|keys| keys.keys())
        .filter(|key| !cleared.contains(*key)).map(|key| (key.clone(), None, None)));
    let missing = missing_keys(records);
    if missing.is_empty() {
        return;
    }
    if let Some(keys) = out.by_test.get_mut(test) {
        keys.retain(|key, _| !missing.contains_key(key));
        if keys.is_empty() {
            out.by_test.remove(test);
        }
    }
    out.missing.insert(test.into(), missing);
}
