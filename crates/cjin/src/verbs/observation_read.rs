use crate::tool_fault::tool_fault;
use cjin_store::{StoredObservation, Unusable};

pub(super) fn observation_read(
    id: &str, read: Result<Option<StoredObservation>, String>,
) -> Result<StoredObservation, String> {
    match read {
        Ok(Some(observation)) => Ok(observation),
        Ok(None) => Err(tool_fault("usage", "cjin show --help", &format!("show knows no result {id}."))),
        Err(e) if Unusable::of(&e).is_some() => Err(e),
        Err(e) => Err(cjin_cases::ToolFault::store_not_ready().error(&e)),
    }
}

#[cfg(test)]
#[path = "observation_read_tests.rs"]
mod tests;
