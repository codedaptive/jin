use cjin_runner::RunError;

pub(super) fn observations(
    id: &str,
    scans: Option<String>,
    edited: Option<&str>,
    refusal: Option<String>,
) -> Result<Option<String>, RunError> {
    let fault = scans.map(|error| format!("{id}: {error}."));
    let message = match (edited, refusal) {
        (Some(file), _) => cjin_rows::changed_while(file, id),
        (None, Some(message)) => message,
        (None, None) => return Ok(fault),
    };
    Err(RunError::Pending {
        message, fault, tracer_fault: false, tree_changed: edited.is_some(), retry_on_change: None, reads: Vec::new(),
    })
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;
