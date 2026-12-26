use crate::{
    newest_own::newest_own, record_reasons::record_reasons, recorded_parts::recorded_parts, unread::Unread, unread_records,
};
use cjin_store::{Newest, Recorded, Registrations, StoredObservation, UNREADABLE_KEY};
use std::collections::HashMap;

pub(crate) fn unread_of(
    test: &str,
    regs: &Registrations,
    histories: &HashMap<(String, String), Vec<Recorded>>,
    output: &dyn Fn(&str) -> Result<Option<String>, String>,
    record: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<Option<Unread>, String> {
    let mut unread = unread_records(test, histories, None, output)?;
    let mut records = Vec::new();
    if let Some((key, reason)) = registration_reason(regs, test) {
        let newest = match histories.get(&(test.to_owned(), key.to_owned())) {
            Some(history) => {
                let (readable, own) = recorded_parts(history);
                newest_own(&readable, &own, output, &record)?
            }
            None => None,
        };
        match newest {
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

#[cfg(test)]
#[path = "unread_of_tests.rs"]
mod tests;
