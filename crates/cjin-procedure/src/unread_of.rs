use crate::{live_unread::live_unread, record_reasons::record_reasons, unread::Unread, unread_records};
use cjin_store::{Newest, Observed, Registrations, StoredObservation};
use std::collections::HashMap;

pub(crate) fn unread_of(
    test: &str,
    regs: &Registrations,
    unanswered: &HashMap<(String, String), Observed>,
    output: &dyn Fn(&str) -> Result<Option<String>, String>,
    record: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<Option<Unread>, String> {
    let newest = match regs.latest_key.get(test) {
        Some(Newest::Unusable(key)) => {
            let own = unanswered.get_key_value(&(test.to_owned(), key.clone()))
                .map(|(pair, history)| (pair.clone(), history.clone())).into_iter().collect();
            if live_unread(&unread_records(test, &own, None, output)?, &record)?.is_empty() {
                regs.missing.get(test).and_then(|reasons| reasons.get(key)).cloned()
            } else {
                None
            }
        }
        _ => None,
    };
    let records = record_reasons(&unread_records(test, unanswered, None, output)?, record)?;
    Ok((newest.is_some() || !records.is_empty()).then(|| Unread { test: test.to_owned(), newest, records }))
}

#[cfg(test)]
#[path = "unread_of_tests.rs"]
mod tests;
