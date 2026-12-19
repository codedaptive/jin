use cjin_runner::RunError;

pub(super) fn observations(
    id: &str,
    unseen: &[&str],
    scans: Option<String>,
    leftovers: &[u32],
    edited: Option<&str>,
    refusal: Option<String>,
    snapshot: impl FnOnce() -> Vec<cjin_rows::Row>,
) -> Result<(), RunError> {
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
    let recurring = (!unseen.is_empty() && !tracer_fault) || !leftovers.is_empty()
        || edited.is_some_and(|name| name != super::changes::LOST);
    let retry_on_change = recurring.then(snapshot);
    Err(RunError::Pending { reads: Vec::new(), retry_on_change, message: reasons.join(" "), fault, tracer_fault, tree_changed: edited.is_some() })
}
