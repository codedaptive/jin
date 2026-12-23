use crate::store_not_ready::store_not_ready;
use crate::tool_fault::tool_fault;
use cjin_store::{StoredObservation, Unusable};

pub(super) fn observation_read(
    id: &str, read: Result<Option<StoredObservation>, String>,
) -> Result<StoredObservation, String> {
    match read {
        Ok(Some(observation)) => Ok(observation),
        Ok(None) => Err(tool_fault("usage", "cjin show --help", &format!("show knows no result {id}."))),
        Err(e) if Unusable::of(&e).is_some() => Err(e),
        Err(e) => Err(store_not_ready(&e)),
    }
}

#[cfg(test)]
#[path = "observation_read_tests.rs"]
mod tests;
