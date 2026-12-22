use super::{selected, Key, Memory, State};
use cjin_store::Observation;
use std::collections::HashMap;

impl Memory {
    pub(super) fn observations_where(state: &State, tests: Option<&[String]>) -> Result<HashMap<Key, Vec<Observation>>, String> {
        let mut out = HashMap::new();
        for (key, records) in selected(&state.runs, tests) {
            let active: Vec<_> = records.iter().filter(|r| !r.1).map(|r| r.0.clone()).collect();
            if !active.is_empty() {
                out.insert(key.clone(), active);
            }
        }
        Ok(out)
    }
}
