use cjin_procedure::record_reasons;
use cjin_store::{Registrations, StoredObservation, UNREADABLE_KEY};

pub(super) fn lost_reason<'a>(
    regs: &'a Registrations,
    test: &str,
    key: &str,
    own: &[(String, String)],
    observation_of: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<Option<&'a str>, String> {
    let Some(reason) = regs.unreadable_inputs.get(test).filter(|keys| keys.contains(key))
        .and_then(|_| regs.missing.get(test)?.get(key)).filter(|reason| *reason != UNREADABLE_KEY) else {
        return Ok(None);
    };
    Ok(record_reasons(own, observation_of)?.is_empty().then_some(reason.as_str()))
}
