// codechi:test zut
use crate::stale_count::stale_count;
use serde_json::json;

#[test]
fn counts_the_larger_of_pending_and_reindex() {
    for (status, expected) in [
        (json!({}), 0),
        (json!({"pendingChanges": {"added": 1, "modified": 2, "removed": 4}}), 7),
        (json!({"index": {"filesNeedingReindex": 5}}), 5),
        (json!({"pendingChanges": {"added": 1, "modified": 2, "removed": 4}, "index": {"filesNeedingReindex": 5}}), 7),
        (json!({"pendingChanges": {"modified": 2}, "index": {"filesNeedingReindex": 5}}), 5),
        (json!({"pendingChanges": {"added": u64::MAX, "modified": 1}}), u64::MAX),
    ] {
        assert_eq!(stale_count(&status), expected, "{status}");
    }
}
