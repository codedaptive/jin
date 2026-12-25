// codechi:test zut
use crate::{catch_up_by::CatchUpBy::{Index, Sync}, status_in_flight::status_in_flight, status_work::StatusWork::{Busy, Failed, Idle, Stale, Unread}};
use cjin_ting::NotYetWhy::{Building, Queued};
use serde_json::json;

#[test]
fn status_in_flight_answers() {
    let full = json!({
        "initialized": true, "version": "1.1.6", "projectPath": "/work", "indexPath": "/work/.ccting",
        "pendingChanges": {"added": 0, "modified": 0, "removed": 0}, "rebuildInProgress": false,
        "index": {"state": "complete", "reindexRecommended": false, "filesNeedingReindex": 0},
        "layerBuild": {"state": "built"}
    });
    let mut unknown_layer = full.clone();
    unknown_layer["layerBuild"]["state"] = json!("building");
    let mut partial_layer = full.clone();
    partial_layer["layerBuild"]["state"] = json!("partial");
    let mut partial_layer_queued = partial_layer.clone();
    partial_layer_queued["indexSync"] = json!({"state":"queued","queuePlace":2});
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
    let mut recommended = full.clone();
    recommended["index"]["reindexRecommended"] = json!(true);
    let mid_sync = r#"{"initialized":true,"version":"1.1.6","projectPath":"/Users/claude/devlop/team-jin/workcrews/edges/scratchpad/ff-sev3-probe-repo","indexPath":"/Users/claude/devlop/team-jin/workcrews/edges/scratchpad/ff-sev3-probe-repo/.ccting","lastIndexed":"2026-12-21T23:42:20.114Z","fileCount":400,"nodeCount":1200,"edgeCount":1200,"dbSizeBytes":1138688,"walSizeBytes":0,"backend":"PersistenceKit (SQLite) — full WAL + search sidecar","journalMode":"wal","nodesByKind":{"file":400,"function":800},"languages":["rust"],"filesByLanguage":{"rust":400},"parsedFilesByLanguage":{"rust":400},"unparsedLanguages":[],"worktreeMismatch":null,"rebuildInProgress":false,"index":{"builtWithVersion":"1.1.6","builtWithExtractionVersion":28,"currentExtractionVersion":28,"reindexRecommended":false,"frameworksChangedSinceIndex":null,"state":"complete","pendingRefs":0,"filesNeedingReindex":0,"filesWithParseErrors":0},"notReadInTime":["pendingChanges"],"indexState":[{"folder":"/Users/claude/devlop/team-jin/workcrews/edges/scratchpad/ff-sev3-probe-repo","revision":"f62aeea49840209734038d332040e98a3f7bd714","writes":1}]}"#;
    let mut old_queued = full.clone();
    old_queued["version"] = json!("1.0.0");
    old_queued["layerBuild"] = json!({"state":"queued","queuePlace":4});
    let mut old_failed = old_queued.clone();
    old_failed["layerBuild"] = json!({"state":"failed"});
    let mut old_partial = old_queued.clone();
    old_partial["layerBuild"] = json!({"state":"partial"});
    old_partial["indexSync"] = json!({"state":"queued","queuePlace":2});
    let mut old_unknown = old_queued.clone();
    old_unknown["layerBuild"] = json!({"state":"building"});
    let with = |key: &str, value| {
        let mut status = full.clone();
        status[key] = value;
        status.to_string()
    };
    let mut late_layer = full.clone();
    late_layer["layerBuild"] = json!({});
    late_layer["notReadInTime"] = json!(["layerBuild.state"]);
    let cases = [
        ("layer missing state", true, with("layerBuild", json!({})), Unread),
        ("layer null state", true, with("layerBuild", json!({"state":null})), Unread),
        ("layer late state", true, late_layer.to_string(), Unread),
        ("layer numeric state", true, with("layerBuild", json!({"state":5})), Unread),
        ("layer boolean state", true, with("layerBuild", json!({"state":true})), Unread),
        ("layer text form", true, with("layerBuild", json!("built")), Unread),
        ("layer numeric form", true, with("layerBuild", json!(5)), Unread),
        ("layer negative place", true, with("layerBuild", json!({"state":"queued","queuePlace":-1})), Unread),
        ("layer fractional place", true, with("layerBuild", json!({"state":"queued","queuePlace":2.5})), Unread),
        ("layer running fractional place", true, with("layerBuild", json!({"state":"running","queuePlace":2.5})), Unread),
        ("layer failed fractional place", true, with("layerBuild", json!({"state":"failed","queuePlace":2.5})), Unread),
        ("layer partial fractional place", true, with("layerBuild", json!({"state":"partial","queuePlace":2.5})), Unread),
        ("layer built fractional place", true, with("layerBuild", json!({"state":"built","queuePlace":2.5})), Unread),
        ("sync running fractional place", true, with("indexSync", json!({"state":"running","queuePlace":2.5})), Unread),
        ("layer float place", true, with("layerBuild", json!({"state":"queued","queuePlace":2.0})), Unread),
        ("layer text place", true, with("layerBuild", json!({"state":"queued","queuePlace":"3"})), Unread),
        ("sync negative place", true, with("indexSync", json!({"state":"queued","queuePlace":-1})), Unread),
        ("sync fractional place", true, with("indexSync", json!({"state":"queued","queuePlace":2.5})), Unread),
        ("sync float place", true, with("indexSync", json!({"state":"queued","queuePlace":2.0})), Unread),
        ("sync text place", true, with("indexSync", json!({"state":"queued","queuePlace":"3"})), Unread),
        ("sync whole place", true, with("indexSync", json!({"state":"queued","queuePlace":3})), Busy(Queued(3))),
        ("layer null place", true, with("layerBuild", json!({"state":"queued","queuePlace":null})), Busy(Building)),
        ("sync null place", true, with("indexSync", json!({"state":"queued","queuePlace":null})), Busy(Building)),
        ("null layer", true, with("layerBuild", json!(null)), Idle),
        ("old layerBuild queued", true, old_queued.to_string(), Idle),
        ("old layerBuild failed", true, old_failed.to_string(), Idle),
        ("old layerBuild partial in flight", true, old_partial.to_string(), Idle),
        ("old layerBuild unknown state", true, old_unknown.to_string(), Idle),
        ("ccting 1.1.6 mid-sync", true, mid_sync.into(), Unread),
        ("layerBuild queued place 4", true, json!({"layerBuild":{"state":"queued","queuePlace":4}}).to_string(), Busy(Queued(4))),
        ("indexBuild queued exit 75", false, json!({"indexBuild":"queued","queuePlace":3}).to_string(), Busy(Queued(3))),
        ("indexBuild building exit 75", false, json!({"indexBuild":"building","root":"/work","message":"building"}).to_string(), Busy(Building)),
        ("indexBuild queued", true, json!({"indexBuild":"queued","root":"/work","message":"queued"}).to_string(), Busy(Building)),
        ("indexBuild unknown text", false, json!({"indexBuild":"rebuilding","root":"/work"}).to_string(), Unread),
        ("layerBuild queued", true, json!({"layerBuild":{"state":"queued"}}).to_string(), Busy(Building)),
        ("layerBuild running", true, json!({"layerBuild":{"state":"running"}}).to_string(), Busy(Building)),
        ("layerBuild unknown state", true, unknown_layer.to_string(), Unread),
        ("layerBuild partial idle", true, partial_layer.to_string(), Idle),
        ("layerBuild partial in flight", true, partial_layer_queued.to_string(), Busy(Queued(2))),
        ("indexSync queued", true, json!({"indexSync":{"state":"queued"}}).to_string(), Busy(Building)),
        ("indexSync running", true, json!({"indexSync":{"state":"running"}}).to_string(), Busy(Building)),
        ("indexJob", true, json!({"indexJob":"rebuildingOrRemoving"}).to_string(), Busy(Building)),
        ("index indexing", true, indexing.to_string(), Busy(Building)),
        ("rebuild in progress", true, rebuilding.to_string(), Busy(Building)),
        ("late pendingChanges", true, late.to_string(), Unread),
        ("missing required keys", true, json!({"initialized":true,"index":{"state":"complete"}}).to_string(), Unread),
        ("failed status", false, full.to_string(), Unread),
        ("not json", true, "not json".into(), Unread),
        ("array", true, "[]".into(), Unread),
        ("layerBuild failed", true, failed.to_string(), Failed),
        ("index failed", true, index_failed.to_string(), Failed),
        ("full built", true, full.to_string(), Idle),
        ("index partial", true, partial.to_string(), Idle),
        ("pending changes", true, stale.to_string(), Stale(Sync)),
        ("files needing reindex", true, reindex.to_string(), Stale(Sync)),
        ("reindex recommended", true, recommended.to_string(), Stale(Index)),
        ("late and left out", true, late_and_left_out.to_string(), Unread),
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
