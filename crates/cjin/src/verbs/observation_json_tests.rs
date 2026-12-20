// codechi:test zut
use super::observation_json::observation_json;
use cjin_store::{StoredObservation, StoredOutcome};
use serde_json::json;

#[test]
fn observation_json_distinguishes_results_skips_and_missing_records() {
    for (name, outcome, expected) in [
        ("result", StoredOutcome::Result("fail".into()), json!({
            "kind": "result", "id": "id", "test": "test", "key": "key",
            "when": "2000-02-29T00:00:00.000Z", "outcome": "fail"
        })),
        ("skip", StoredOutcome::Skip, json!({
            "kind": "skip", "id": "id", "test": "test", "key": "key",
            "when": "2000-02-29T00:00:00.000Z"
        })),
        ("damaged", StoredOutcome::Damaged("bad output".into()), json!({
            "kind": "missing", "id": "id", "test": "test", "key": "key",
            "when": "2000-02-29T00:00:00.000Z", "reason": "bad output"
        })),
    ] {
        let seen = StoredObservation {
            id: "id".into(), test: "test".into(), key: "key".into(), time: 951782400000, outcome,
        };
        let value = observation_json(&seen);
        assert_eq!(value, expected, "{name}");
        if name != "result" {
            assert!(value.get("outcome").is_none(), "{name}");
        }
    }
}
