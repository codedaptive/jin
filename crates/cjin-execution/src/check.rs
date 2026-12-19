use cjin_runner::RunError;

pub(super) fn observations(
    id: &str,
    unseen: &[&str],
    scans: Option<String>,
    edited: Option<&str>,
    refusal: Option<String>,
    snapshot: impl FnOnce() -> Vec<cjin_rows::Row>,
) -> Result<Option<String>, RunError> {
    let unseen: Vec<_> = unseen.iter().copied().filter(|entry| !entry.ends_with(" (Protected)")).collect();
    let unannounced = |entry: &&str| entry.ends_with(" (NotInjected)");
    let tracer_fault = scans.is_some() || unseen.iter().any(|e| !unannounced(e));
    let mut reasons = Vec::new();
    if !unseen.is_empty() {
        reasons.push(format!("{id}: the tracer could not see {}. Its reads are unknown.", unseen.join(", ")));
        if unseen.iter().any(unannounced) {
            reasons.push("A child did not announce its start. It may have been killed before the tracer loaded.".into());
        }
    }
    if let Some(error) = scans {
        reasons.push(format!("{id}: {error}."));
    }
    if tracer_fault {
        reasons.push("Repeat the same command. If it recurs, report this tracer fault to Jin's creator.".into());
    }
    let fault = (!reasons.is_empty()).then(|| reasons.join(" "));
    let (message, retry_on_change) = match (edited, refusal) {
        (Some(file), _) => (cjin_rows::changed_while(file, id), (file != super::changes::LOST).then(snapshot)),
        (None, Some(message)) => (message, None),
        (None, None) => return Ok(fault),
    };
    Err(RunError::Pending {
        message, fault, tracer_fault: false, tree_changed: edited.is_some(), retry_on_change, reads: Vec::new(),
    })
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;
