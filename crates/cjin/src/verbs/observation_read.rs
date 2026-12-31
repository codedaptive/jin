use crate::tool_fault::tool_fault;
use cjin_store::{StoredObservation, Unusable};
use serde_json::json;

pub(super) fn observation_read(
    id: &str,
    read: Result<Option<StoredObservation>, String>,
) -> Result<Result<StoredObservation, (serde_json::Value, String)>, String> {
    match read {
        Ok(Some(o)) => Ok(Ok(o)),
        Ok(None) => Ok(Err((
            json!({"kind": "not-found", "id": id}),
            tool_fault("usage", "cjin show --help", &format!("show knows no result {id}.")),
        ))),
        Err(e) if Unusable::of(&e).is_some() => Err(e),
        Err(e) => Ok(Err((
            json!({"kind": "store-unusable", "reason": e}),
            format!("the stored output of result {id} cannot be read ({e})."),
        ))),
    }
}
