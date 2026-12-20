use super::not_known::NotKnown;
use super::not_known_reason::Reason;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn unkept(
    stored: &[(String, String, String)],
    causes: &BTreeMap<(String, String), Reason>,
    kept: &BTreeSet<(String, String)>,
) -> Vec<NotKnown> {
    let mut reasons = BTreeMap::new();
    for ((file, _), &cause) in causes {
        let reason = reasons.entry(file).or_insert(cause);
        *reason = cause.min(*reason);
    }
    for (file, _) in kept {
        reasons.remove(file);
    }
    stored.iter().filter_map(|(file, _, _)| {
        reasons.remove(file).map(|reason| NotKnown { path: file.clone(), reason })
    }).collect()
}
