use cjin_store::{Observation, Store, Unusable};
use std::collections::HashMap;

pub(crate) fn held_observations(store: &(dyn Store + Sync), tests: &[String])
    -> Result<HashMap<(String, String), Vec<Observation>>, String> {
    match store.observations_of(tests) {
        Err(error) if Unusable::of(&error).is_some() => Ok(HashMap::new()),
        read => read,
    }
}

#[cfg(test)]
#[path = "held_observations_tests.rs"]
mod tests;
