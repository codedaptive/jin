// codechi:test zut
use crate::reasons::reasons;
use serde_json::json;

#[test]
fn describes_reasons() {
    for (name, status, expected) in [
        ("joined", json!({"completeness": {"reasons": [
            {"kind": "stale", "detail": "pending: a.rs"}, {"kind": "parse", "detail": ""}
        ]}}), Some("stale: pending: a.rs; parse")),
        ("missing kind skipped", json!({"completeness": {"reasons": [
            {"detail": "ignored"}, {"kind": "stale", "detail": "x"}
        ]}}), Some("stale: x")),
        ("no reasons", json!({"completeness": {}}), None),
        ("empty reasons", json!({"completeness": {"reasons": []}}), None),
    ] {
        assert_eq!(reasons(&status), expected.map(String::from), "{name}");
    }
}
