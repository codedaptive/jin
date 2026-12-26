use crate::{live_unread::live_unread, record_reasons::record_reasons, unread::Unread, unread_records};
use cjin_store::{Newest, Observed, Registrations, StoredObservation, UNREADABLE_KEY};
use std::collections::HashMap;

pub(crate) fn unread_of(
    test: &str,
    regs: &Registrations,
    histories: &HashMap<(String, String), Observed>,
    output: &dyn Fn(&str) -> Result<Option<String>, String>,
    record: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<Option<Unread>, String> {
    let mut unread = unread_records(test, histories, None, output)?;
    let mut records = Vec::new();
    if let Some((key, reason)) = registration_reason(regs, test) {
        match newest_own(histories.get(&(test.to_owned(), key.to_owned())), output, &record)? {
            Some(id) => unread.push((id, reason.to_owned())),
            None => records.push(vec![reason.to_owned()]),
        }
    }
    records.extend(record_reasons(&unread, record)?);
    Ok((!records.is_empty()).then(|| Unread { test: test.to_owned(), records }))
}

fn registration_reason<'a>(regs: &'a Registrations, test: &str) -> Option<(&'a str, &'a str)> {
    let Newest::Unusable(key) = regs.latest_key.get(test)? else { return None };
    let reason = regs.missing.get(test)?.get(key)?;
    (reason != UNREADABLE_KEY).then_some((key.as_str(), reason.as_str()))
}

fn newest_own(
    history: Option<&Observed>,
    output: &dyn Fn(&str) -> Result<Option<String>, String>,
    record: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<Option<String>, String> {
    let (unread, readable) = match history {
        Some(Observed::Read(rows)) => (Vec::new(), rows),
        Some(Observed::Missing(history)) => {
            let own: Vec<_> = history.unread.iter().filter(|(_, reason)| reason != UNREADABLE_KEY).cloned().collect();
            (live_unread(&own, record)?, &history.readable)
        }
        None => return Ok(None),
    };
    Ok(readable.iter().filter(|row| !matches!(output(&row.id), Ok(None))).map(|row| (row.time, row.id.clone()))
        .chain(unread.into_iter().map(|(time, id, _)| (time, id)))
        .max_by_key(|(time, _)| *time).map(|(_, id)| id))
}

#[cfg(test)]
#[path = "unread_of_tests.rs"]
mod tests;
