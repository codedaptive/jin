use crate::cases::Listed;
use crate::scope::Scope;
use std::collections::BTreeMap;

pub(crate) fn listed_elsewhere(listed: &BTreeMap<String, Vec<Listed>>, scope: &Scope, id: &str, level: &str, test: &str) -> bool {
    listed.values().flatten()
        .any(|entry| entry.case.id == test && !entry.file.ends_with('/') && !entry.belongs_to(scope, id, level))
}
