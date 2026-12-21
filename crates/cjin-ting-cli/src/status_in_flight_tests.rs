// codechi:test zut
use crate::status_in_flight::status_in_flight;
use serde_json::json;

#[test]
fn status_in_flight_answers() {
    let full = json!({
        "initialized": true, "version": "1.1.6", "projectPath": "/work", "indexPath": "/work/.ccting",
        "pendingChanges": {"added": 0, "modified": 0, "removed": 0}, "rebuildInProgress": false,
        "index": {"state": "complete", "reindexRecommended": false, "filesNeedingReindex": 0},
        "layerBuild": {"state": "built"}
    });
    let mut failed = full.clone();
    failed["layerBuild"]["state"] = json!("failed");
    let mut partial = full.clone();
    partial["index"]["state"] = json!("partial");
    let mut stale = full.clone();
    stale["pendingChanges"]["added"] = json!(3);
    let mut indexing = full.clone();
    indexing["index"]["state"] = json!("indexing");
    let mut rebuilding = full.clone();
    rebuilding["rebuildInProgress"] = json!(true);
    let mut late = full.clone();
    late.as_object_mut().unwrap().remove("pendingChanges");
    late["notReadInTime"] = json!(["pendingChanges"]);
    let mut late_and_left_out = late.clone();
    late_and_left_out["index"].as_object_mut().unwrap().remove("filesNeedingReindex");
    let mut reindex = full.clone();
    reindex["index"]["filesNeedingReindex"] = json!(5);
    let cases = [
        ("indexBuild building exit 75", false, json!({"indexBuild":"building","root":"/work","message":"building"}).to_string(), true),
        ("indexBuild queued", true, json!({"indexBuild":"queued","root":"/work","message":"queued"}).to_string(), true),
        ("layerBuild queued", true, json!({"layerBuild":{"state":"queued"}}).to_string(), true),
        ("layerBuild running", true, json!({"layerBuild":{"state":"running"}}).to_string(), true),
        ("layerBuild waiting", true, json!({"layerBuild":{"state":"waiting"}}).to_string(), true),
        ("indexSync queued", true, json!({"indexSync":{"state":"queued"}}).to_string(), true),
        ("indexSync running", true, json!({"indexSync":{"state":"running"}}).to_string(), true),
        ("indexJob", true, json!({"indexJob":"rebuildingOrRemoving"}).to_string(), true),
        ("index indexing", true, indexing.to_string(), true),
        ("rebuild in progress", true, rebuilding.to_string(), true),
        ("late pendingChanges", true, late.to_string(), true),
        ("missing required keys", true, json!({"initialized":true,"index":{"state":"complete"}}).to_string(), true),
        ("failed status", false, full.to_string(), true),
        ("not json", true, "not json".into(), true),
        ("array", true, "[]".into(), true),
        ("layerBuild failed", true, failed.to_string(), false),
        ("full built", true, full.to_string(), false),
        ("index partial", true, partial.to_string(), false),
        ("pending changes", true, stale.to_string(), false),
        ("files needing reindex", true, reindex.to_string(), false),
        ("late and left out", true, late_and_left_out.to_string(), true),
    ];
    let mut failures = Vec::new();
    for (name, success, stdout, expected) in cases {
        let actual = status_in_flight(success, &stdout);
        if actual != expected {
            failures.push(format!("{name}: expected {expected}, got {actual}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
