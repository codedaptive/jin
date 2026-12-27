// codechi:test zut
use crate::not_read_in_time::not_read_in_time;
use serde_json::json;

#[test]
fn late_fields_in_read_order() {
    let original = &[("fresh", "fresh"), ("pending", "pending")][..];
    let index = &[
        ("initialized", "initialized"),
        ("state", "index.state"),
        ("pendingChanges", "pendingChanges"),
        ("reindexRecommended", "index.reindexRecommended"),
        ("filesNeedingReindex", "index.filesNeedingReindex"),
    ][..];
    let layer = &[("layerBuild", "layerBuild"), ("layerBuild.state", "layerBuild.state")][..];
    let mut failures = Vec::new();
    for (answer, read, expected) in [
        (json!({}), original, Some(vec![])),
        (json!({"notReadInTime": null}), original, Some(vec![])),
        (json!({"notReadInTime": []}), original, Some(vec![])),
        (json!({"notReadInTime": ["pending", "fresh"]}), original, Some(vec!["fresh", "pending"])),
        (json!({"notReadInTime": ["headCount", "pending"]}), original, Some(vec!["pending"])),
        (json!({"notReadInTime": "fresh"}), original, None),
        (json!({"notReadInTime": ["fresh", 1]}), original, None),
        (json!({"notReadInTime": ["index"]}), index, Some(vec!["state", "reindexRecommended", "filesNeedingReindex"])),
        (json!({"notReadInTime": ["indexSync"]}), index, Some(vec![])),
        (json!({"notReadInTime": ["ind"]}), index, Some(vec![])),
        (json!({"notReadInTime": ["index.state"]}), index, Some(vec!["state"])),
        (json!({"notReadInTime": ["state"]}), index, Some(vec!["state"])),
        (json!({"notReadInTime": ["index.reindexRecommended"]}), index, Some(vec!["reindexRecommended"])),
        (json!({"notReadInTime": ["filesNeedingReindex", "pendingChanges"]}), index, Some(vec!["pendingChanges", "filesNeedingReindex"])),
        (json!({"notReadInTime": ["state"]}), layer, Some(vec![])),
        (json!({"notReadInTime": ["layerBuild"]}), layer, Some(vec!["layerBuild"])),
        (json!({"notReadInTime": ["layerBuild.state"]}), layer, Some(vec!["layerBuild.state"])),
        (json!({"notReadInTime": ["layerBuild", "layerBuild.state"]}), layer, Some(vec!["layerBuild", "layerBuild.state"])),
    ] {
        let actual = not_read_in_time(&answer, read);
        if actual != expected {
            failures.push(format!("{answer}, read {read:?}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
