use crate::tool_fault::tool_fault;
use cjin_store::{StoredObservation, Unusable};

pub(super) fn observation_read(
    id: &str,
    read: Result<Option<StoredObservation>, String>,
) -> Result<StoredObservation, String> {
    match read {
        Ok(Some(o)) => Ok(o),
        Ok(None) => Err(tool_fault("usage", "cjin show --help", &format!("show knows no result {id}."))),
        Err(e) if Unusable::of(&e).is_some() => Err(e),
        Err(e) => Err(format!("the stored output of result {id} cannot be read ({e}).")),
    }
}
