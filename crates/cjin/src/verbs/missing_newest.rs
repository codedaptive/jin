use super::lost_reason::lost_reason;
use super::missing_unread::missing_unread;
use super::unread_reasons::unread_reasons;
use cjin_store::{MissingHistory, Registrations, StoredObservation};
use std::collections::HashSet;

pub(super) fn missing_newest(
    test: &str,
    key: &str,
    history: &MissingHistory,
    named: &mut HashSet<String>,
    output: impl Fn(&str) -> Result<Option<String>, String>,
    observation_of: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
    registrations: impl FnOnce() -> Result<Registrations, String>,
) -> Result<String, String> {
    let unread = missing_unread(history, &output)?;
    let regs = registrations()?;
    let registration = lost_reason(&regs, test, key, &history.unread, &history.readable, &output, &observation_of)?;
    unread_reasons(&unread, registration, named, observation_of)
}
