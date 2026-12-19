use cjin_runner::RunError;

#[cfg(test)]
#[path = "check_tests.rs"]
pub(crate) mod tests;

pub(super) fn observations(
    id: &str,
    unseen: &[&str],
    scans: Option<String>,
    leftovers: &[u32],
    edited: Option<&str>,
    refusal: Option<String>,
    snapshot: impl FnOnce() -> Vec<cjin_rows::Row>,
) -> Result<(), RunError> {
    for entry in unseen.iter().filter(|entry| !entry.ends_with(" (Protected)")) {
        cjin_runner::tracer_fault(&format!("{id}: {entry}"));
    }
    if let Some(error) = scans {
        cjin_runner::tracer_fault(&format!("{id}: {error}"));
    }
    let mut reasons = Vec::new();
    if !leftovers.is_empty() {
        reasons.push(format!(
            "{id} left child processes running {leftovers:?}. Stop and wait for every child before the test ends."
        ));
    }
    if let Some(file) = &edited {
        reasons.push(cjin_rows::changed_while(file, id));
    } else if reasons.is_empty() {
        reasons.extend(refusal);
    }
    if reasons.is_empty() {
        return Ok(());
    }
    Err(RunError::Pending {
        reads: Vec::new(),
        retry_on_change: (edited.is_none() && !leftovers.is_empty()).then(snapshot),
        message: reasons.join(" "),
        fault: None,
        tracer_fault: false,
        tree_changed: edited.is_some(),
    })
}
