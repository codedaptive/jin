use super::utc_millis::utc_millis;
use cjin_store::{StoredObservation, StoredOutcome};
use serde_json::json;

pub(super) fn observation_json(seen: &StoredObservation) -> serde_json::Value {
    let mut object = json!({
        "id": seen.id,
        "test": seen.test,
        "key": seen.key,
        "when": utc_millis(seen.time),
    });
    match &seen.outcome {
        StoredOutcome::Result(text) => {
            object["kind"] = json!("result");
            object["outcome"] = json!(text);
        }
        StoredOutcome::Skip => object["kind"] = json!("skip"),
        StoredOutcome::Damaged(reason) => {
            object["kind"] = json!("missing");
            object["reason"] = json!(reason);
        }
    }
    object
}
