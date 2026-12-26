use super::{selected, Key, Memory, State};
use cjin_store::{recorded_history, DamagedRecord, RecordTime, Recorded};
use std::collections::HashMap;

impl Memory {
    pub(super) fn observations_where(state: &State, tests: &[String]) -> HashMap<Key, Vec<Recorded>> {
        let mut out = HashMap::new();
        for (key, records) in selected(&state.runs, Some(tests)) {
            let mut damaged = Vec::new();
            let mut readable = Vec::new();
            for (obs, _, _, _, time) in records.iter().filter(|run| !run.1) {
                match state.unreadable.get(&obs.id) {
                    Some(reason) => damaged.push(DamagedRecord {
                        time: RecordTime::At(*time), id: obs.id.clone(), reason: reason.clone(),
                    }),
                    None => readable.push(obs.clone()),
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
