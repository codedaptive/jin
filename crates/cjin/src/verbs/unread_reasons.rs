use cjin_procedure::{distinct_reasons, record_reasons};
use cjin_store::StoredObservation;
use std::collections::HashSet;

pub(super) fn unread_reasons(
    unread: &[(String, String)],
    registration: Option<(Option<String>, &str)>,
    named: &mut HashSet<String>,
    observation_of: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<String, String> {
    let mut pairs: Vec<_> = unread.iter().filter(|(id, _)| !named.contains(id)).cloned().collect();
    let mut groups = Vec::new();
    match registration {
        Some((Some(id), reason)) if !named.contains(&id) => pairs.push((id, reason.to_string())),
        Some((None, reason)) => groups.push(vec![reason.to_string()]),
        _ => {}
    }
    named.extend(pairs.iter().map(|(id, _)| id.clone()));
    groups.extend(record_reasons(&pairs, observation_of)?);
    Ok(distinct_reasons(&groups).join("; "))
}
