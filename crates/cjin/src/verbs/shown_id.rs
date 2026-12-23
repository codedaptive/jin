use super::missed::missed;
use super::observation_read::observation_read;
use super::stored_output::stored_output;
use crate::tool_fault::tool_fault;
use cjin_store::{StoredObservation, StoredOutcome, Unusable};

pub(super) fn shown_id(
    id: &str, read: Result<Option<StoredObservation>, String>,
    output: &dyn Fn() -> Result<Option<String>, String>,
) -> Result<String, String> {
    let StoredObservation { test, outcome, .. } = observation_read(id, read)?;
    match outcome {
        StoredOutcome::Damaged(reason) => Ok(missed(id, &test, &reason)),
        StoredOutcome::Skip => Ok(format!("{id} is a skip of {test}: the test did not run, so it has no output.\n")),
        StoredOutcome::Result(_) => match output() {
            Ok(Some(text)) => Ok(stored_output(text)),
            Ok(None) => Err(tool_fault("usage", "cjin show --help", &format!("show knows no result {id}."))),
            Err(e) if Unusable::of(&e).is_some() => Err(e),
            Err(e) => Ok(missed(id, &test, &e)),
        },
    }
}
