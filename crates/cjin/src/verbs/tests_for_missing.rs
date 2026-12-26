use super::lost_reason::lost_reason;
use cjin_store::{Observation, Registrations, StoredObservation};

#[allow(clippy::type_complexity)]
pub(super) fn tests_for_missing(
    regs: &Registrations,
    test: &str,
    key: &str,
    pairs: Vec<(String, String)>,
    rows: &[Observation],
    output: impl Fn(&str) -> Result<Option<String>, String>,
    observation_of: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<(Vec<(String, String)>, Option<(Option<String>, String)>), String> {
    let registration = lost_reason(regs, test, key, &pairs, rows, output, observation_of)?
        .map(|(id, reason)| (id, reason.to_owned()));
    Ok((pairs, registration))
}
