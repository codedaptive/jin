use crate::live_unread::live_unread;
use cjin_store::{Observation, StoredObservation, UNREADABLE_KEY};

pub fn newest_own(
    readable: &[Observation],
    own: &[(String, String)],
    output: impl Fn(&str) -> Result<Option<String>, String>,
    record: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<Option<String>, String> {
    let mut rows: Vec<_> = readable.iter().filter(|row| !matches!(output(&row.id), Ok(None)))
        .map(|row| (row.time, row.id.clone())).collect();
    let own: Vec<_> = own.iter().filter(|(_, reason)| reason != UNREADABLE_KEY).cloned().collect();
    rows.extend(live_unread(&own, record)?.into_iter().map(|(time, id, _)| (time, id)));
    Ok(rows.into_iter().max_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1))).map(|(_, id)| id))
}

#[cfg(test)]
#[path = "newest_own_tests.rs"]
mod tests;
