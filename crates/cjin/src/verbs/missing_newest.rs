use super::lost_reason::lost_reason;
use super::missing_unread::missing_unread;
use cjin_store::{Observation, Registrations, StoredObservation};

#[allow(clippy::type_complexity)]
pub(super) fn missing_newest(
    test: &str,
    key: &str,
    unread: &[(String, String)],
    readable: &[Observation],
    regs: &Registrations,
    output: impl Fn(&str) -> Result<Option<String>, String>,
    observation_of: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<(Vec<(String, String)>, Option<(Option<String>, String)>), String> {
    let pairs = missing_unread(test, unread, readable, &output)?;
    let registration = lost_reason(regs, test, key, unread, readable, &output, &observation_of)?;
    Ok((pairs, registration))
}
