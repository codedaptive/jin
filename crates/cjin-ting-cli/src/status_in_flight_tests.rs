// codechi:test zut
use crate::{status_in_flight::status_in_flight, status_work::StatusWork::{Busy, Failed, Idle}};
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
    let mut index_failed = full.clone();
    index_failed["index"]["state"] = json!("failed");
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
        ("indexBuild building exit 75", false, json!({"indexBuild":"building","root":"/work","message":"building"}).to_string(), Busy),
        ("indexBuild queued", true, json!({"indexBuild":"queued","root":"/work","message":"queued"}).to_string(), Busy),
        ("layerBuild queued", true, json!({"layerBuild":{"state":"queued"}}).to_string(), Busy),
        ("layerBuild running", true, json!({"layerBuild":{"state":"running"}}).to_string(), Busy),
        ("layerBuild waiting", true, json!({"layerBuild":{"state":"waiting"}}).to_string(), Busy),
        ("indexSync queued", true, json!({"indexSync":{"state":"queued"}}).to_string(), Busy),
        ("indexSync running", true, json!({"indexSync":{"state":"running"}}).to_string(), Busy),
        ("indexJob", true, json!({"indexJob":"rebuildingOrRemoving"}).to_string(), Busy),
        ("index indexing", true, indexing.to_string(), Busy),
        ("rebuild in progress", true, rebuilding.to_string(), Busy),
        ("late pendingChanges", true, late.to_string(), Busy),
        ("missing required keys", true, json!({"initialized":true,"index":{"state":"complete"}}).to_string(), Busy),
        ("failed status", false, full.to_string(), Busy),
        ("not json", true, "not json".into(), Busy),
        ("array", true, "[]".into(), Busy),
        ("layerBuild failed", true, failed.to_string(), Failed),
        ("index failed", true, index_failed.to_string(), Failed),
        ("full built", true, full.to_string(), Idle),
        ("index partial", true, partial.to_string(), Idle),
        ("pending changes", true, stale.to_string(), Idle),
        ("files needing reindex", true, reindex.to_string(), Idle),
        ("late and left out", true, late_and_left_out.to_string(), Busy),
    ];
    let mut failures = Vec::new();
    for (name, success, stdout, expected) in cases {
        let actual = status_in_flight(success, &stdout);
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
