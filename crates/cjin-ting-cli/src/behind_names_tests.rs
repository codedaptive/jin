// codechi:test zut
use crate::behind_names::behind_names;
use serde_json::{json, Value};

#[test]
fn only_complete_lists_covering_pending_give_distinct_names() {
    let checkpoint = |reasons: Value| json!({"completeness": {"reasons": reasons}});
    let pending = json!({"detail": "pending: a, b"});
    let disk = json!({"detail": "2 files differ on disk from the index: a, b"});
    for (value, count, expected) in [
        (checkpoint(json!([pending])), 2, Some(vec!["a".to_owned(), "b".to_owned()])),
        (checkpoint(json!([disk])), 1, Some(vec!["a".to_owned(), "b".to_owned()])),
        (
            checkpoint(json!([pending, {"detail": "pending: b, c"}])),
            3,
            Some(vec!["a".to_owned(), "b".to_owned(), "c".to_owned()]),
        ),
        (json!({}), 0, None),
        (checkpoint(json!([])), 0, None),
        (checkpoint(json!([{"detail": "pending: a, b, +5 more"}])), 2, None),
        (checkpoint(json!([pending, {"kind": "stale"}])), 2, None),
        (checkpoint(json!([pending, {"detail": "incomplete-index"}])), 2, None),
        (checkpoint(json!([pending])), 3, None),
        (checkpoint(json!([{"detail": "pending: a, a"}])), 2, None),
    ] {
        assert_eq!(behind_names(&value, count), expected, "{value}, pending={count}");
    }
}
