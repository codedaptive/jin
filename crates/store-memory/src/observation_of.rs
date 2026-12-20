use super::{run_by_id, State};
use cjin_store::{stored_outcome_of, StoredObservation};
use std::convert::Infallible;

pub(super) fn observation_of(state: &State, id: &str) -> Result<Option<StoredObservation>, String> {
    let Some(((test, key), (obs, _, output, _))) = run_by_id(state, id) else {
        return Ok(None);
    };
    let Ok(outcome) = stored_outcome_of(&obs.outcome, || Ok::<_, Infallible>([output]));
    Ok(Some(StoredObservation {
        id: obs.id.clone(),
        test: test.clone(),
        key: key.clone(),
        time: obs.id.parse::<i64>().map_err(|e| e.to_string())?,
        outcome,
    }))
}
