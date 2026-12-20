use super::{run_by_id, State};
use cjin_store::{classify_outcome, StoredObservation};
use std::convert::Infallible;

pub(super) fn observation_of(state: &State, id: &str) -> Result<Option<StoredObservation>, String> {
    let Some(((test, key), (obs, _, output, _, time))) = run_by_id(state, id) else {
        return Ok(None);
    };
    let Ok(outcome) = classify_outcome(obs.outcome.clone(), || Ok::<_, Infallible>([output]));
    Ok(Some(StoredObservation {
        id: obs.id.clone(),
        test: test.clone(),
        key: key.clone(),
        time: *time,
        outcome,
    }))
}
