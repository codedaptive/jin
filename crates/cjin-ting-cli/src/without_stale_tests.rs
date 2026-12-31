// codechi:test zut
use crate::without_stale::without_stale;
use serde_json::json;

#[test]
fn zeroes_the_stale_counts_and_keeps_the_rest() {
    for (status, expected) in [
        (
            json!({"version": "1.1.6", "pendingChanges": {"added": 1, "modified": 2, "removed": 4}, "index": {"state": "complete", "filesNeedingReindex": 5}}),
            json!({"version": "1.1.6", "pendingChanges": {"added": 0, "modified": 0, "removed": 0}, "index": {"state": "complete", "filesNeedingReindex": 0}}),
        ),
        (
            json!({"pendingChanges": {"added": 3}}),
            json!({"pendingChanges": {"added": 0, "modified": 0, "removed": 0}}),
        ),
    ] {
        assert_eq!(without_stale(&status), expected, "{status}");
    }
}
