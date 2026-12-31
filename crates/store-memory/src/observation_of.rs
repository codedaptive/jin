use super::{run_by_id, State};
use cjin_store::{classify_outcome, StoredObservation};

pub(super) fn observation_of(state: &State, id: &str) -> Result<Option<StoredObservation>, String> {
    let Some(((test, key), (obs, _, _, _, time))) = run_by_id(state, id) else {
        return Ok(None);
    };
    Ok(Some(StoredObservation {
        id: obs.id.clone(),
        test: test.clone(),
        key: key.clone(),
        time: *time,
        outcome: classify_outcome(obs.outcome.clone()),
    }))
}
