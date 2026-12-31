use cjin_procedure::newest_own;
use cjin_store::{Newest, Observation, Registrations, StoredObservation, UNREADABLE_KEY};

pub(super) fn lost_reason(
    regs: &Registrations,
    test: &str,
    key: &str,
    own: &[(String, String)],
    readable: &[Observation],
    output: impl Fn(&str) -> Result<Option<String>, String>,
    observation_of: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<Option<(Option<String>, String)>, String> {
    if !matches!(regs.latest_key.get(test), Some(Newest::Unusable(newest)) if newest == key) {
        return Ok(None);
    }
    let Some(reason) = regs.missing.get(test).and_then(|keys| keys.get(key)).filter(|reason| *reason != UNREADABLE_KEY) else {
        return Ok(None);
    };
    let newest = newest_own(readable, own, output, observation_of)?;
    Ok(Some((newest, reason.clone())))
}
