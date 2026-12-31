use cjin_execution::OwnWrite;
use cjin_rows::RunEvidence;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

pub(super) fn listing_lock_evidence(
    top: &Path, workspace: Option<&Path>, locks: &BTreeMap<String, OwnWrite>, mut evidence: Option<Arc<RunEvidence>>,
) -> Option<Arc<RunEvidence>> {
    let made = workspace.map(|folder| folder.join("Cargo.lock")).filter(|lock| {
        locks.contains_key(&cjin_cases::normal_path(&lock.strip_prefix(top).unwrap_or(lock).to_string_lossy()))
    });
    if let Some(lock) = made {
        Arc::make_mut(evidence.get_or_insert_with(Default::default)).created.insert(lock);
    }
    evidence
}

#[cfg(test)]
#[path = "listing_lock_evidence_tests.rs"]
mod tests;
