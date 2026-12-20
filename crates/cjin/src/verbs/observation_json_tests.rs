// codechi:test zut
use super::observation_json::observation_json;
use cjin_store::{StoredObservation, StoredOutcome};

#[test]
fn observation_json_distinguishes_results_from_skips() {
    for (name, outcome, expected) in [
        ("result", StoredOutcome::Result("fail".into()), serde_json::json!({
            "kind": "result", "id": "id", "test": "test", "key": "key",
            "when": "2000-02-29T00:00:00.000Z", "outcome": "fail"
        })),
        ("skip", StoredOutcome::Skip, serde_json::json!({
            "kind": "skip", "id": "id", "test": "test", "key": "key",
            "when": "2000-02-29T00:00:00.000Z"
        })),
    ] {
        let seen = StoredObservation {
            id: "id".into(), test: "test".into(), key: "key".into(), time: 951782400000, outcome,
        };
        let text = observation_json(&seen);
        assert!(text.ends_with('\n') && !text.strip_suffix('\n').unwrap().ends_with('\n'), "{name}");
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value, expected, "{name}");
        if name == "skip" {
            assert!(value.get("outcome").is_none(), "{name}");
        }
    }
}
