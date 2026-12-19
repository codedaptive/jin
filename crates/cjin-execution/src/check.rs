use cjin_runner::RunError;

pub(super) fn observations(
    id: &str,
    scans: Option<String>,
    leftovers: &[u32],
    edited: Option<&str>,
    refusal: Option<String>,
    snapshot: impl FnOnce() -> Vec<cjin_rows::Row>,
) -> Result<(), RunError> {
    let tracer_fault = scans.is_some();
    let mut reasons = Vec::new();
    if let Some(error) = scans {
        reasons.push(format!("{id}: {error}."));
        reasons.push("Repeat the same command. If it recurs, report this tracer fault to Jin's creator.".into());
    }
    let fault = (!reasons.is_empty()).then(|| reasons.join(" "));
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
    let recurring = !leftovers.is_empty()
        || edited.is_some_and(|name| name != super::changes::LOST);
    let retry_on_change = recurring.then(snapshot);
    Err(RunError::Pending { reads: Vec::new(), retry_on_change, message: reasons.join(" "), fault, tracer_fault, tree_changed: edited.is_some() })
}
