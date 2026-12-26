use cjin_procedure::{distinct_reasons, record_reasons};
use cjin_store::StoredObservation;
use std::collections::HashSet;

pub(super) fn unread_reasons(
    unread: &[(String, String)],
    registration: Option<&str>,
    named: &mut HashSet<String>,
    observation_of: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<String, String> {
    let unnamed: Vec<_> = unread.iter().filter(|(id, _)| !named.contains(id)).cloned().collect();
    named.extend(unnamed.iter().map(|(id, _)| id.clone()));
    let mut groups: Vec<_> = registration.map(|reason| vec![reason.to_string()]).into_iter().collect();
    groups.extend(record_reasons(&unnamed, observation_of)?);
    Ok(distinct_reasons(&groups).join("; "))
}
