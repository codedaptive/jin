use super::{selected, Key, Memory, State};
use cjin_store::{
    known_outcome, read_outcome, recorded_history, test_kind, DamagedRecord, RecordTime, Recorded, RunnerKinds, UNKNOWN_OUTCOME,
};
use std::collections::HashMap;

impl Memory {
    pub(super) fn observations_where(state: &State, tests: &[String], kinds: &RunnerKinds) -> HashMap<Key, Vec<Recorded>> {
        let mut out = HashMap::new();
        for (key, records) in selected(&state.runs, Some(tests)) {
            let kind = test_kind(kinds, &key.0);
            let mut damaged = Vec::new();
            let mut readable = Vec::new();
            for (obs, _, output, _, time) in records.iter().filter(|run| !run.1) {
                match state.unreadable.get(&obs.id) {
                    Some(reason) => damaged.push(DamagedRecord {
                        time: RecordTime::At(*time), id: obs.id.clone(), reason: reason.clone(),
                    }),
                    None if !known_outcome(&obs.outcome) => damaged.push(DamagedRecord {
                        time: RecordTime::At(*time), id: obs.id.clone(), reason: UNKNOWN_OUTCOME.into(),
                    }),
                    None => {
                        let mut obs = obs.clone();
                        obs.outcome = read_outcome(kind, obs.outcome, &key.0, output);
                        readable.push(obs);
                    }
                }
            }
            let history = recorded_history(damaged, readable, state.lost.contains(key));
            if !history.is_empty() {
                out.insert(key.clone(), history);
            }
        }
        out
    }
}

#[cfg(test)]
#[path = "observations_where_tests.rs"]
mod tests;
