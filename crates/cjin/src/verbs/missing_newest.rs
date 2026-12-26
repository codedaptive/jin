use super::lost_reason::lost_reason;
use super::missing_unread::missing_unread;
use cjin_store::{MissingHistory, Registrations, StoredObservation};

#[allow(clippy::type_complexity)]
pub(super) fn missing_newest(
    test: &str,
    key: &str,
    history: &MissingHistory,
    regs: &Registrations,
    output: impl Fn(&str) -> Result<Option<String>, String>,
    observation_of: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<(Vec<(String, String)>, Option<(Option<String>, String)>), String> {
    let unread = missing_unread(history, &output)?;
    let registration = lost_reason(regs, test, key, &history.unread, &history.readable, &output, &observation_of)?
        .map(|(id, reason)| (id, reason.to_owned()));
    Ok((unread, registration))
}
