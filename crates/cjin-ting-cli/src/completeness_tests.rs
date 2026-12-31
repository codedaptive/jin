// codechi:test zut
use crate::completeness::completeness;
use cjin_ting::NotReady::Incomplete;
use serde_json::json;

#[test]
fn judges_completeness() {
    for (name, status, expected) in [
        ("absent", json!({}), Ok(())),
        ("complete", json!({"completeness": {"complete": true}}), Ok(())),
        ("incomplete", json!({"completeness": {"complete": false}}),
            Err((Incomplete("completeness: {\"complete\":false}".into()), vec!["completeness.complete false".into()]))),
        ("empty", json!({"completeness": {}}),
            Err((Incomplete("completeness: {}".into()), vec!["completeness {}".into()]))),
        ("with reason", json!({"completeness": {"complete": false, "reasons": [
            {"kind": "stale", "detail": "x"}
        ]}}), Err((Incomplete("stale: x".into()), vec!["completeness.complete false".into()]))),
    ] {
        assert_eq!(completeness(&status), expected, "{name}");
    }
}
