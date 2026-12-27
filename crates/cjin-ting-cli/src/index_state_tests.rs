// codechi:test zut
use crate::{index_state::index_state, status_gap::StatusGap};
use cjin_ting::NotReady::{Failed, Incomplete, NoIndex};
use serde_json::json;

#[test]
fn judges_index_state() {
    for (name, status, expected, expected_gap) in [
        ("complete", json!({"index": {"state": "complete"}}), Ok(()), None),
        ("absent despite incomplete", json!({"completeness": {"complete": false}}), Ok(()), None),
        ("partial", json!({"index": {"state": "partial"}}),
            Err((Incomplete("index state partial".into()), vec!["index.state partial".into()])), None),
        ("failed with reasons", json!({"index": {"state": "failed"}, "completeness": {"reasons": [
            {"kind": "stale", "detail": "x"}, {"kind": "parse", "detail": ""}
        ]}}), Err((Failed("stale: x; parse".into()), vec!["index.state failed".into()])), None),
        ("unknown", json!({"index": {"state": "weird"}}),
            Err((NoIndex, vec!["index.state weird".into()])), Some(StatusGap::UnknownState)),
        ("non-text", json!({"index": {"state": 3}}),
            Err((NoIndex, vec![])), Some(StatusGap::Unread)),
    ] {
        let mut gap = None;
        let actual = index_state(&status, |found| {
            gap = Some(found);
            NoIndex
        });
        assert_eq!(actual, expected, "{name}");
        assert_eq!(gap, expected_gap, "{name}");
    }
}
