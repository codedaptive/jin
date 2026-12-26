use cjin_store::{timed_unread, Newest, Observation, Registrations, StoredObservation, UNREADABLE_KEY};

pub(super) fn lost_reason<'a>(
    regs: &'a Registrations,
    test: &str,
    key: &str,
    own: &[(String, String)],
    readable: &[Observation],
    output: impl Fn(&str) -> Result<Option<String>, String>,
    observation_of: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<Option<(Option<String>, &'a str)>, String> {
    if !matches!(regs.latest_key.get(test), Some(Newest::Unusable(newest)) if newest == key) {
        return Ok(None);
    }
    let Some(reason) = regs.missing.get(test).and_then(|keys| keys.get(key)).filter(|reason| *reason != UNREADABLE_KEY) else {
        return Ok(None);
    };
    let mut records: Vec<_> = readable.iter().filter(|row| !matches!(output(&row.id), Ok(None)))
        .map(|row| (row.time, row.id.clone())).collect();
    for pair in own.iter().filter(|(_, reason)| reason != UNREADABLE_KEY) {
        let read = observation_of(&pair.0);
        if !matches!(read, Ok(None)) {
            let timed = timed_unread(std::slice::from_ref(pair), |_| read.clone())?;
            records.extend(timed.into_iter().map(|(time, id, _)| (time, id)));
        }
    }
    let newest = records.into_iter().max_by_key(|(time, _)| *time).map(|(_, id)| id);
    Ok(Some((newest, reason.as_str())))
}
