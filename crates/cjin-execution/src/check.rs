use cjin_runner::{Ending, RunError, Unkept};

pub(super) fn observations(
    id: &str,
    ids: &[String],
    program: &str,
    unseen: &[&str],
    scans: Option<String>,
    unkept: Option<Unkept>,
    refusal: Option<String>,
) -> (Option<String>, Option<RunError>) {
    let unseen: Vec<_> = unseen.iter().copied().filter(|entry| cjin_tracer::protected_program(entry).is_none()).collect();
    let unannounced = |entry: &&str| entry.ends_with(" (NotInjected)");
    let mut reasons = Vec::new();
    if !unseen.is_empty() {
        reasons.push(format!("{id}: the tracer could not see {}. The results of {} stand without those reads.",
            unseen.join(", "), ids.join(", ")));
        if unseen.iter().any(unannounced) {
            reasons.push("A child did not announce its start. It may have been killed before the tracer loaded.".into());
        }
    }
    if let Some(error) = scans {
        reasons.push(format!("{id}: the trace of {program} could not be read: {error}. Its reads are unknown."));
    }
    let untraced = (!reasons.is_empty()).then(|| reasons.join(" "));
    let message = unkept.as_ref().map(|reason| reason.message(cjin_rows::Ran::Test { id, tests_left: ids })).or(refusal);
    let held = message.map(|message| RunError::from(Ending::Pending {
        message, fault: None, tracer_fault: false, unkept, retry_on_change: None, reads: Vec::new(),
    }));
    (untraced, held)
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;
