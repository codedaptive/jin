use cjin_ting::stale_names;
use serde_json::Value;
use std::collections::BTreeSet;

pub(crate) fn behind_names(value: &Value, pending: u64) -> Option<Vec<String>> {
    let reasons = value["completeness"]["reasons"].as_array()?;
    if reasons.is_empty() {
        return None;
    }
    let mut names = BTreeSet::new();
    for reason in reasons {
        names.extend(stale_names(reason["detail"].as_str()?)?);
    }
    (names.len() >= usize::try_from(pending).ok()?).then(|| names.into_iter().collect())
}
