//! Check every available input even when another part of this test's trace is missing.
use cjin_runner::RunError;

/// A damaged trace outranks a refusal. An edit also stops launches under the current plan.
pub(super) fn observations(
    id: &str,
    unseen: &[&str],
    scans: Option<String>,
    leftovers: &[u32],
    edited: Option<String>,
    untracked: Option<&String>,
) -> Result<(), RunError> {
    let tracer_fault = scans.is_some() || unseen.iter().any(|e| !e.ends_with(" (Protected)"));
    let mut reasons = Vec::new();
    if !unseen.is_empty() {
        reasons.push(format!("{id}: the tracer could not see {}. Its reads are unknown.", unseen.join(", ")));
        if unseen.iter().any(|e| e.ends_with(" (Protected)")) {
            reasons.push("Use a traceable copy of the program.".into());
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
        reasons.push(format!("{file} changed while {id} ran. Prove again when nothing is editing the tree."));
    } else if reasons.is_empty() {
        if let Some(file) = untracked {
            reasons.push(super::untracked_read(id, file));
        }
    }
    if reasons.is_empty() {
        return Ok(());
    }
    Err(RunError::Pending { message: reasons.join(" "), fault, tracer_fault, tree_changed: edited.is_some() })
}
