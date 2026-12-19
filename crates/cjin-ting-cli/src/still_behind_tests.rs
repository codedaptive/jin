// codechi:test zut
use crate::still_behind::still_behind;
use serde_json::json;
use std::collections::BTreeSet;

#[test]
fn still_behind_cases() {
    let left_out = BTreeSet::from(["skip.rs".into(), "other".into()]);
    let empty = BTreeSet::new();
    for (value, success, excluded, expected) in [
        (json!({"fresh": true, "pending": 0}), true, &left_out, None),
        (json!({}), true, &left_out, None),
        (json!({}), false, &left_out, Some("stale: Ting's index has not caught up with the working tree")),
        (json!({"pending": 1, "fresh": false}), true, &left_out, Some("stale: 1 file pending in Ting's index")),
        (json!({"pending": 2, "fresh": false}), true, &left_out, Some("stale: 2 files pending in Ting's index")),
        (json!({"pending": 0, "fresh": false}), true, &left_out, Some("stale: Ting's index has not caught up with the working tree")),
        (json!({"fresh": false, "completeness": {"reasons": [
            {"kind": "incomplete"}, {"kind": "cut-short", "detail": ""}, {"kind": "other", "detail": "x"}
        ]}}), true, &left_out, Some("incomplete; cut-short; other: x")),
        (json!({"pending": 2, "fresh": false, "completeness": {"reasons": [
            {"kind": "stale", "detail": "2 files differ on disk from the index: skip.rs, other/a.rs"}
        ]}}), true, &left_out, None),
        (json!({"pending": 3, "fresh": false, "completeness": {"reasons": [
            {"kind": "stale", "detail": "2 files differ on disk from the index: skip.rs, other/a.rs"}
        ]}}), true, &left_out, Some("stale: 3 files pending in Ting's index")),
        (json!({"pending": 1, "fresh": false, "completeness": {"reasons": [
            {"kind": "stale", "detail": "pending: skip.rs"}
        ]}}), true, &left_out, None),
        (json!({"pending": 3, "fresh": false, "completeness": {"reasons": [
            {"kind": "stale", "detail": "3 files differ on disk from the index: skip.rs, a.rs, others/b.rs"}
        ]}}), true, &left_out, Some("stale: a.rs, others/b.rs")),
        (json!({"pending": 1, "fresh": false, "completeness": {"reasons": [
            {"kind": "stale", "detail": "pending: skip.rs"}, {"kind": "incomplete", "detail": "x"}
        ]}}), true, &left_out, Some("incomplete: x")),
        (json!({"pending": 5, "fresh": false, "completeness": {"reasons": [
            {"kind": "stale", "detail": "5 files differ on disk from the index: skip.rs, +4 more"}
        ]}}), true, &left_out, Some("stale: 5 files differ on disk from the index: skip.rs, +4 more")),
        (json!({"pending": 1, "fresh": false, "completeness": {"reasons": [
            {"kind": "stale", "detail": "1 file differs on disk from the index: a.rs"}
        ]}}), true, &empty, Some("stale: 1 file differs on disk from the index: a.rs")),
        (json!({"pending": 1, "fresh": false, "completeness": {"reasons": [
            {"kind": "stale", "detail": "1 file differs on disk from the index: a.rs"}
        ]}}), true, &left_out, Some("stale: 1 file differs on disk from the index: a.rs")),
        (json!({"pending": 2, "fresh": false, "completeness": {"reasons": [
            {"kind": "stale", "detail": "pending: skip.rs"},
            {"kind": "stale", "detail": "1 file differs on disk from the index: skip.rs"}
        ]}}), true, &left_out, Some("stale: 2 files pending in Ting's index")),
        (json!({"pending": 1, "fresh": false, "completeness": {"reasons": [
            {"kind": "stale", "detail": "two pending"}
        ]}}), true, &left_out, Some("stale: two pending")),
    ] {
        assert_eq!(still_behind(&value, success, excluded), expected.map(str::to_owned), "{value}");
    }
}
