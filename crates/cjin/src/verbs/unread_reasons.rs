use cjin_procedure::record_reasons;
use cjin_store::StoredObservation;
use std::collections::HashMap;

#[allow(clippy::type_complexity)]
pub(super) fn unread_reasons(
    keys: &[(Vec<(String, String)>, Option<(Option<String>, String)>)],
    observation_of: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
    combine: impl Fn(&[Vec<String>]) -> Vec<String>,
) -> Result<Vec<String>, String> {
    let mut owner = HashMap::new();
    let mut all = Vec::new();
    for (at, (unread, registration)) in keys.iter().enumerate() {
        let with_id = registration.iter().filter_map(|(id, reason)| Some((id.clone()?, reason.clone())));
        for (id, reason) in unread.iter().cloned().chain(with_id) {
            owner.entry(id.clone()).or_insert(at);
            all.push((id, reason));
        }
    }
    keys.iter().enumerate().map(|(at, (_, registration))| {
        let owned: Vec<_> = all.iter().filter(|(id, _)| owner[id] == at).cloned().collect();
        let mut groups: Vec<_> = registration.iter().filter(|(id, _)| id.is_none())
            .map(|(_, reason)| vec![reason.clone()]).collect();
        groups.extend(record_reasons(&owned, &observation_of)?);
        Ok(combine(&groups).join("; "))
    }).collect()
}
