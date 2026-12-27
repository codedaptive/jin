// codechi:test zut
use crate::{parse_status::parse_status, status_gap::StatusGap};
use cjin_ting::{NotReady::*, NotYetWhy::{Building, Queued}};
use serde_json::json;
use std::path::Path;

#[test]
fn names_what_held_the_wait() {
    let status = |added: u64, modified: u64, removed: u64, layer: &str| json!({
        "initialized": true, "projectPath": "/r", "version": "1.1.6",
        "pendingChanges": {"added": added, "modified": modified, "removed": removed},
        "rebuildInProgress": false,
        "index": {"state": "complete", "reindexRecommended": false, "filesNeedingReindex": 0},
        "layerBuild": {"state": layer},
    });
    let mut failures = Vec::new();
    for (name, answer, expected) in [
        ("one part", status(0, 12, 0, "built"), vec!["pendingChanges.modified 12"]),
        ("two parts", status(3, 0, 1, "built"), vec!["pendingChanges.added 3", "pendingChanges.removed 1"]),
        ("a layer state", status(0, 0, 0, "running"), vec!["layerBuild.state running"]),
        ("ready", status(0, 0, 0, "built"), vec![]),
        ("building with a place", json!({"indexBuild": "building", "queuePlace": 3, "root": "/r"}), vec!["indexBuild building"]),
        ("queued", json!({"indexBuild": "queued", "queuePlace": 3, "root": "/r"}), vec!["indexBuild queued"]),
        ("an index state with pending changes", {
            let mut answer = status(3, 0, 0, "built");
            answer["index"]["state"] = json!("partial");
            answer
        }, vec!["index.state partial", "pendingChanges.added 3"]),
        ("pending changes with files needing reindexing", {
            let mut answer = status(0, 2, 0, "built");
            answer["index"]["filesNeedingReindex"] = json!(4);
            answer["index"]["reindexRecommended"] = json!(true);
            answer
        }, vec!["pendingChanges.modified 2", "index.filesNeedingReindex 4", "index.reindexRecommended true"]),
        ("a layer state, pending changes and a late part, in order", {
            let mut answer = status(1, 0, 0, "running");
            answer["notReadInTime"] = json!(["filesNeedingReindex"]);
            answer
        }, vec!["layerBuild.state running", "pendingChanges.added 1", "notReadInTime [\"filesNeedingReindex\"]"]),
        ("a partial layer with a late part", {
            let mut answer = status(0, 0, 0, "partial");
            answer["index"].as_object_mut().unwrap().remove("filesNeedingReindex");
            answer["notReadInTime"] = json!(["filesNeedingReindex"]);
            answer
        }, vec!["layerBuild.state partial", "notReadInTime [\"filesNeedingReindex\"]"]),
        ("a late list in Ting's order", {
            let mut answer = status(0, 0, 0, "built");
            answer["index"] = json!({"state": "complete"});
            answer["notReadInTime"] = json!(["reindexRecommended", "filesNeedingReindex"]);
            answer
        }, vec!["notReadInTime [\"reindexRecommended\",\"filesNeedingReindex\"]"]),
        ("a late index state names no state part", {
            let mut answer = status(0, 0, 0, "built");
            answer["index"]["state"] = json!("partial");
            answer["notReadInTime"] = json!(["state"]);
            answer
        }, vec!["notReadInTime [\"state\"]"]),
        ("a late completeness names no completeness part", {
            let mut answer = status(0, 0, 0, "built");
            answer["completeness"] = json!({"complete": false});
            answer["notReadInTime"] = json!(["completeness"]);
            answer
        }, vec!["notReadInTime [\"completeness\"]"]),
        ("a late index state with completeness short", {
            let mut answer = status(0, 0, 0, "built");
            answer["index"].as_object_mut().unwrap().remove("state");
            answer["completeness"] = json!({"complete": false});
            answer["notReadInTime"] = json!(["state"]);
            answer
        }, vec!["completeness.complete false", "notReadInTime [\"state\"]"]),
        ("a queued layer job without its place", {
            let mut answer = status(0, 0, 0, "built");
            answer["layerBuild"] = json!({"state": "queued", "queuePlace": 4});
            answer
        }, vec!["layerBuild.state queued"]),
        ("a queue place that is not a whole number", {
            let mut answer = status(0, 0, 0, "built");
            answer["layerBuild"] = json!({"state": "queued", "queuePlace": -1});
            answer
        }, vec![]),
        ("two jobs in flight", {
            let mut answer = status(0, 0, 0, "queued");
            answer["indexSync"] = json!({"state": "running"});
            answer
        }, vec!["layerBuild.state queued", "indexSync.state running"]),
        ("a failed layer with pending changes", status(0, 0, 2, "failed"),
            vec!["layerBuild.state failed", "pendingChanges.removed 2"]),
        ("completeness without complete", {
            let mut answer = status(0, 0, 0, "built");
            answer["completeness"] = json!({});
            answer
        }, vec!["completeness {}"]),
    ] {
        let actual = parse_status(Some(0), &answer.to_string(), "", Path::new("/r")).3;
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn status_answers() {
    let clipped = format!("  {}é", "a".repeat(199));
    let mut failures = Vec::new();
    for (code, stdout, stderr, expected) in [
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":true,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5},"indexSync":{"state":"building"}}"#, "", Err(NotYet(Building))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"failed","reindexRecommended":false,"filesNeedingReindex":0}}"#, "", Err(Stale("pending changes: 1 added, 0 modified, 0 removed".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"failed","reindexRecommended":false,"filesNeedingReindex":5}}"#, "", Err(Stale("files needing reindexing: 5".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"failed","reindexRecommended":true,"filesNeedingReindex":0}}"#, "", Err(Stale("reindex recommended".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"partial","reindexRecommended":false,"filesNeedingReindex":5}}"#, "", Err(Stale("files needing reindexing: 5".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0},"completeness":{"complete":false}}"#, "", Err(Stale("reindex recommended".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":true,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"failed","reindexRecommended":false,"filesNeedingReindex":0}}"#, "", Err(NotYet(Building))),
        (Some(1), r#"{"indexBuild":"building","root":"/r"}"#, "", Err(NotYet(Building))),
        (Some(1), r#"{"indexBuild":"queued","root":"/r"}"#, "", Err(NotYet(Building))),
        (Some(1), r#"{"indexBuild":"queued","queuePlace":"x"}"#, "", Err(Failed(
            r#"ccting answered an index build note Jin cannot read: {"indexBuild":"queued","queuePlace":"x"}"#.into()))),
        (Some(1), "", "Ting not initialized in /tmp", Err(NoIndex)),
        (Some(1), "", "Failed to get status: busy\n", Err(Failed("Failed to get status: busy".into()))),
        (Some(3), "", "", Err(Failed("ccting status exited 3 and printed nothing".into()))),
        (None, "", " ", Err(Failed("ccting status exited by a signal and printed nothing".into()))),
        (Some(0), clipped.as_str(), "", Err(PlainText("a".repeat(199)))),
        (Some(0), "  working\n", "", Err(PlainText("working".into()))),
        (Some(0), r#"{"initialized":false}"#, "", Err(NoIndex)),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.0.0"}"#, "", Err(TooOld("1.0.0".into()))),
        (Some(0), "{}", "", Err(Incomplete("ccting status left out: initialized, projectPath, version, rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":true,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}"#, "", Err(NotYet(Building))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"indexing","reindexRecommended":false,"filesNeedingReindex":0}}"#, "", Err(NotYet(Building))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"partial","reindexRecommended":false,"filesNeedingReindex":0}}"#, "", Err(Incomplete("index state partial".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"failed","reindexRecommended":false,"filesNeedingReindex":0}}"#, "", Err(Failed("index state failed".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"unknown","reindexRecommended":false,"filesNeedingReindex":0}}"#, "",
            Err(Incomplete(r#"ccting status gave a state Jin does not know: {"initialized":true,"projectPath":"/r","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"unknown","reindexRecommended":false,"filesNee"#.into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"completeness":{"complete":false,"reasons":[{"kind":"gap","detail":"a.rs"},{"kind":"pending","detail":""}]}}"#, "",
            Err(Incomplete("gap: a.rs; pending".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"completeness":{}}"#, "",
            Err(Incomplete("completeness: {}".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":1,"modified":2,"removed":3}}"#, "",
            Err(Stale("pending changes: 1 added, 2 modified, 3 removed".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","index":{"state":"complete"}}"#, "",
            Err(Incomplete("ccting status left out: version, rebuildInProgress, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.2","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0},"pendingChanges":{"added":0,"modified":0,"removed":0}}"#, "",
            Err(Stale("reindex recommended".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","rebuildInProgress":false,"index":{"state":"complete"},"pendingChanges":{}}"#, "",
            Err(Incomplete("ccting status left out: version, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","rebuildInProgress":false,"index":{"state":"complete"},"pendingChanges":{"added":0,"modified":0}}"#, "",
            Err(Incomplete("ccting status left out: version, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","index":{"state":"complete"},"pendingChanges":{"added":0,"modified":0,"removed":0}}"#, "",
            Err(Incomplete("ccting status left out: version, rebuildInProgress, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}"#, "", Ok(())),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"completeness":{"complete":true,"reasons":[]}}"#, "", Ok(())),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false},"notReadInTime":["filesNeedingReindex"]}"#, "",
            Err(Incomplete("ccting status did not read in time: filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false}}"#, "",
            Err(Incomplete("ccting status left out: filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5}}"#, "",
            Err(Stale("files needing reindexing: 5".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":5}}"#, "",
            Err(Stale("files needing reindexing: 5".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":"x"}}"#, "",
            Err(Incomplete(r#"ccting status gave a state Jin does not know: {"initialized":true,"projectPath":"/r","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNee"#.into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":"x"}}"#, "",
            Err(Incomplete(r#"ccting status gave a state Jin does not know: {"initialized":true,"projectPath":"/r","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNe"#.into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":11,"pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}"#, "",
            Err(Incomplete(r#"ccting status gave a state Jin does not know: {"initialized":true,"projectPath":"/r","version":11,"pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeeding"#.into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.4","projectPath":"/r","indexPath":"/o/wo/a/.ccting","lastIndexed":"2026-12-19T04:16:09.415Z","pendingChanges":{"added":0,"modified":0,"removed":0},"worktreeMismatch":null,"rebuildInProgress":false,"index":{"builtWithVersion":"0.2.0","builtWithExtractionVersion":28,"currentExtractionVersion":28,"state":"complete"},"notReadInTime":["reindexRecommended","frameworksChangedSinceIndex","filesNeedingReindex","filesWithParseErrors"]}"#, "",
            Err(Incomplete("ccting status did not read in time: reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":[]}"#, "", Ok(())),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":null}"#, "", Ok(())),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":true}"#, "", Err(Incomplete("ccting status left out: state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","index":{"state":"indexing"}}"#, "", Err(Incomplete("ccting status left out: rebuildInProgress, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","index":{"state":"partial"}}"#, "", Err(Incomplete("ccting status left out: rebuildInProgress, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","index":{"state":"unknown"}}"#, "", Err(Incomplete("ccting status left out: rebuildInProgress, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","index":{"state":"complete"},"completeness":{"complete":false}}"#, "", Err(Incomplete("ccting status left out: rebuildInProgress, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","layerBuild":{"state":"running"}}"#, "", Err(Incomplete("ccting status left out: rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","layerBuild":{"state":"queued","queuePlace":3},"notReadInTime":["rebuildInProgress","state","pendingChanges","reindexRecommended","filesNeedingReindex"]}"#, "", Err(NotYet(Queued(3)))),
        (Some(0), r#"{"initialized":true,"version":"1.1.4","projectPath":"/r","indexPath":"/Users/claude/devlop/team-jin/zwt/edges/.ccting","lastIndexed":"2026-12-19T04:16:09.415Z","dbSizeBytes":38707200,"walSizeBytes":0,"journalMode":"wal","pendingChanges":{"added":0,"modified":0,"removed":0},"worktreeMismatch":null,"rebuildInProgress":false,"index":{"builtWithVersion":"0.2.0","builtWithExtractionVersion":28,"currentExtractionVersion":28,"reindexRecommended":false,"frameworksChangedSinceIndex":null,"state":"complete","filesNeedingReindex":0,"filesWithParseErrors":0},"notReadInTime":["fileCount","nodeCount","edgeCount","nodesByKind","languages","filesByLanguage","parsedFilesByLanguage","unparsedLanguages","pendingRefs"],"indexState":[{"folder":"/Users/claude/devlop/team-jin/zwt/edges","revision":"d6790afcd7ee65406a84a34d9d81d4ef6610ac58","writes":2}],"layerBuild":{"state":"queued","queuePlace":11}}"#, "", Err(NotYet(Queued(11)))),
        (Some(0), r#"{"initialized":true,"version":"1.1.4","projectPath":"/r","indexPath":"/w/a/.ccting","layerBuild":{"state":"queued","queuePlace":163}}"#, "",
            Err(Incomplete("ccting status left out: rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.4","projectPath":"/r","indexPath":"/w/a/.ccting","layerBuild":{"state":"building"}}"#, "",
            Err(Incomplete("ccting status left out: rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{}}"#, "",
            Err(Incomplete("ccting status left out: layerBuild.state".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":null},"indexSync":{"state":"running"}}"#, "",
            Err(Incomplete("ccting status left out: layerBuild.state".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{},"notReadInTime":["layerBuild.state"]}"#, "",
            Err(Incomplete("ccting status did not read in time: layerBuild.state".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":null},"notReadInTime":["layerBuild"]}"#, "",
            Err(Incomplete("ccting status did not read in time: layerBuild".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{},"notReadInTime":["layerBuild","layerBuild.state"]}"#, "",
            Err(Incomplete("ccting status did not read in time: layerBuild, layerBuild.state".into()))),
        (Some(0), r#"{"layerBuild":{"state":5}}"#, "", Err(Incomplete("ccting status left out: initialized, projectPath, version, rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"layerBuild":{"state":true}}"#, "", Err(Incomplete("ccting status left out: initialized, projectPath, version, rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"layerBuild":"built"}"#, "", Err(Incomplete("ccting status left out: initialized, projectPath, version, rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"layerBuild":5}"#, "", Err(Incomplete("ccting status left out: initialized, projectPath, version, rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"layerBuild":{},"notReadInTime":"layerBuild"}"#, "", Err(Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{},"notReadInTime":"layerBuild"}"#.into()))),
        (Some(0), r#"{"layerBuild":{},"notReadInTime":[5]}"#, "", Err(Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{},"notReadInTime":[5]}"#.into()))),
        (Some(0), r#"{"layerBuild":{"state":"queued","queuePlace":2.5}}"#, "", Err(Incomplete("ccting status left out: initialized, projectPath, version, rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"failed"}}"#, "", Err(Failed("layer build failed".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","layerBuild":{"state":"built"},"pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}"#, "", Ok(())),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","layerBuild":{"state":"partial"},"pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}"#, "", Err(Incomplete("layer build partial".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.4","projectPath":"/r","indexPath":"/w/a/.ccting"}"#, "",
            Err(Incomplete("ccting status left out: rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.4","projectPath":"/r","indexPath":"/o/wo/a/.ccting","lastIndexed":"2026-12-19T04:16:09.415Z","worktreeMismatch":null,"rebuildInProgress":false,"index":{"builtWithVersion":"0.2.0","builtWithExtractionVersion":28,"currentExtractionVersion":28,"state":"complete"},"notReadInTime":["reindexRecommended","frameworksChangedSinceIndex","filesNeedingReindex","filesWithParseErrors"]}"#, "",
            Err(Incomplete("ccting status did not read in time: reindexRecommended, filesNeedingReindex; left out: pendingChanges".into()))),
        (Some(0), r#"{"initialized":true,"projectPath":"/r","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":"x"}"#, "",
            Err(Incomplete(r#"ccting status gave a state Jin does not know: {"initialized":true,"projectPath":"/r","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNe"#.into()))),
    ] {
        let actual = parse_status(code, stdout, stderr, Path::new("/r")).0;
        if actual != expected {
            failures.push(format!("{stdout} {stderr}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn status_names_its_gap() {
    let mut failures = Vec::new();
    for (stdout, expected) in [
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5},"indexSync":{"state":"building"}}"#, StatusGap::Read),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"failed","reindexRecommended":false,"filesNeedingReindex":0}}"#, StatusGap::Settled),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"failed"}}"#, StatusGap::Settled),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false},"notReadInTime":["filesNeedingReindex"]}"#, StatusGap::Late),
        (r#"{"initialized":true,"version":"1.1.4","projectPath":"/r","indexPath":"/o/wo/a/.ccting","lastIndexed":"2026-12-19T04:16:09.415Z","pendingChanges":{"added":0,"modified":0,"removed":0},"worktreeMismatch":null,"rebuildInProgress":false,"index":{"builtWithVersion":"0.2.0","builtWithExtractionVersion":28,"currentExtractionVersion":28,"state":"complete"},"notReadInTime":["reindexRecommended","frameworksChangedSinceIndex","filesNeedingReindex","filesWithParseErrors"]}"#, StatusGap::Late),
        (r#"{"initialized":true,"version":"1.1.4","projectPath":"/r","indexPath":"/o/wo/a/.ccting","lastIndexed":"2026-12-19T04:16:09.415Z","worktreeMismatch":null,"rebuildInProgress":false,"index":{"builtWithVersion":"0.2.0","builtWithExtractionVersion":28,"currentExtractionVersion":28,"state":"complete"},"notReadInTime":["reindexRecommended","frameworksChangedSinceIndex","filesNeedingReindex","filesWithParseErrors"]}"#, StatusGap::Unread),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}"#, StatusGap::Read),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":[]}"#, StatusGap::Read),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["filesNeedingReindex"]}"#, StatusGap::Late),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.2","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["pendingChanges"]}"#, StatusGap::Late),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"partial","reindexRecommended":false,"filesNeedingReindex":0}}"#, StatusGap::Read),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"completeness":{"complete":false,"reasons":[{"kind":"gap","detail":"a.rs"},{"kind":"pending","detail":""}]}}"#, StatusGap::Read),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"unknown","reindexRecommended":false,"filesNeedingReindex":0}}"#, StatusGap::UnknownState),
        (r#"{"initialized":true,"projectPath":"/r","index":{"state":5}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{},"notReadInTime":["layerBuild.state"]}"#, StatusGap::Late),
        (r#"{"layerBuild":{"state":5}}"#, StatusGap::Unread),
        (r#"{"layerBuild":{"state":"queued","queuePlace":2.5}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","layerBuild":{"state":"building"}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","layerBuild":{"state":"running"}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","layerBuild":{"state":"queued","queuePlace":163}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":true}"#, StatusGap::Unread),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","index":{"state":"indexing"}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"projectPath":"/r","index":{"state":"partial"}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"projectPath":"/r","index":{"state":"unknown"}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"projectPath":"/r","index":{"state":"complete"},"completeness":{"complete":false}}"#, StatusGap::Unread),
        (r#"{"indexBuild":"rebuilding","root":"/r"}"#, StatusGap::UnknownState),
        (r#"{"indexBuild":"queued","root":"/r"}"#, StatusGap::Read),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":1,"modified":2,"removed":3}}"#, StatusGap::Read),
    ] {
        let actual = parse_status(Some(0), stdout, "", Path::new("/r")).1;
        if actual != expected {
            failures.push(format!("{stdout}: expected {expected:?}, got {actual:?}"));
        }
    }
    for (stdout, expected) in [
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":true,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5},"indexSync":{"state":"building"}}"#, (Err(NotYet(Building)), StatusGap::Read)),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"building","reindexRecommended":false,"filesNeedingReindex":0}}"#, (Err(Stale("pending changes: 1 added, 0 modified, 0 removed".into())), StatusGap::Read)),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5},"notReadInTime":["pendingChanges"]}"#, (Err(Stale("files needing reindexing: 5".into())), StatusGap::Read)),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false},"layerBuild":{"state":"partial"},"notReadInTime":["filesNeedingReindex"]}"#, (Err(Incomplete("ccting status did not read in time: filesNeedingReindex".into())), StatusGap::Late)),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["index"]}"#, (Err(Incomplete("ccting status did not read in time: state, reindexRecommended, filesNeedingReindex".into())), StatusGap::Late)),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"partial","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["state"]}"#, (Err(Incomplete("ccting status did not read in time: state".into())), StatusGap::Late)),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["indexSync"]}"#, (Err(Incomplete("ccting status left out: state".into())), StatusGap::Unread)),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":true,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false},"layerBuild":{"state":"partial"},"notReadInTime":["filesNeedingReindex"]}"#, (Err(NotYet(Building)), StatusGap::Read)),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false},"layerBuild":{"state":"partial"},"notReadInTime":["filesNeedingReindex"]}"#, (Err(Stale("pending changes: 1 added, 0 modified, 0 removed".into())), StatusGap::Read)),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":1,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"},"indexSync":{"state":"building"}}"#, (Err(Stale("pending changes: 0 added, 1 modified, 0 removed".into())), StatusGap::Read)),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"indexSync":{"state":"building"}}"#, (Err(NotYet(Building)), StatusGap::UnknownState)),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"partial","reindexRecommended":false,"filesNeedingReindex":0},"completeness":{"complete":false},"indexSync":{"state":"building"}}"#, (Err(Stale("pending changes: 1 added, 0 modified, 0 removed".into())), StatusGap::Read)),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["pendingChanges"]}"#, (Err(Incomplete("ccting status did not read in time: pendingChanges".into())), StatusGap::Late)),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"partial","filesNeedingReindex":0},"notReadInTime":["reindexRecommended"]}"#, (Err(Stale("pending changes: 1 added, 0 modified, 0 removed".into())), StatusGap::Read)),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"index":{"state":"partial","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["pendingChanges"]}"#, (Err(Incomplete("ccting status did not read in time: pendingChanges".into())), StatusGap::Late)),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"index":{"state":"failed","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["pendingChanges"]}"#, (Err(Incomplete("ccting status did not read in time: pendingChanges".into())), StatusGap::Late)),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"index":{"state":"indexing","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["pendingChanges"]}"#, (Err(NotYet(Building)), StatusGap::Read)),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"completeness":{"complete":false,"reasons":[{"kind":"gap","detail":"a.rs"}]},"notReadInTime":["pendingChanges"]}"#, (Err(Incomplete("ccting status did not read in time: pendingChanges".into())), StatusGap::Late)),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":true,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["pendingChanges"]}"#, (Err(NotYet(Building)), StatusGap::Read)),
    ] {
        let (answer, gap, _, _) = parse_status(Some(0), stdout, "", Path::new("/r"));
        let actual = (answer, gap);
        if actual != expected {
            failures.push(format!("{stdout}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn status_answers_for_its_own_folder() {
    let ready = json!({
        "initialized": true, "version": "1.1.6", "projectPath": "/r", "rebuildInProgress": false,
        "pendingChanges": {"added": 0, "modified": 0, "removed": 0},
        "index": {"state": "complete", "reindexRecommended": false, "filesNeedingReindex": 0}
    });
    let with = |parts: &[(&str, serde_json::Value)]| {
        let mut status = ready.clone();
        for (key, value) in parts {
            status[*key] = value.clone();
        }
        status
    };
    let pending = json!({"added": 1, "modified": 0, "removed": 0});
    let mut missing = with(&[("pendingChanges", pending.clone())]);
    missing.as_object_mut().unwrap().remove("projectPath");
    let mut late = ready.clone();
    late.as_object_mut().unwrap().remove("projectPath");
    late["notReadInTime"] = json!(["projectPath"]);
    let cases = [
        ("this folder", ready.clone(), Some(Ok(())), StatusGap::Read),
        ("another folder", with(&[("projectPath", json!("/other"))]), Some(Err(NoIndex)), StatusGap::Read),
        ("a folder above, pending", with(&[("projectPath", json!("/")), ("pendingChanges", pending.clone())]), Some(Err(NoIndex)), StatusGap::Read),
        ("no folder, pending", missing, Some(Err(Incomplete("ccting status left out: projectPath".into()))), StatusGap::Unread),
        ("null folder", with(&[("projectPath", json!(null))]), Some(Err(Incomplete("ccting status left out: projectPath".into()))), StatusGap::Unread),
        ("late folder", late, Some(Err(Incomplete("ccting status did not read in time: projectPath".into()))), StatusGap::Late),
        ("numeric folder", with(&[("projectPath", json!(5))]), None, StatusGap::Unread),
        ("null mismatch", with(&[("worktreeMismatch", json!(null))]), Some(Ok(())), StatusGap::Read),
        ("false mismatch", with(&[("worktreeMismatch", json!(false))]), Some(Ok(())), StatusGap::Read),
        ("mismatch, pending", with(&[("worktreeMismatch", json!({"indexRoot": "/main"})), ("pendingChanges", pending)]), Some(Err(NoIndex)), StatusGap::Read),
        ("mismatch naming no index", with(&[("worktreeMismatch", json!({}))]), Some(Err(NoIndex)), StatusGap::Read),
        ("true mismatch", with(&[("worktreeMismatch", json!(true))]), None, StatusGap::Unread),
        ("text mismatch", with(&[("worktreeMismatch", json!("/main"))]), None, StatusGap::Unread),
        ("note for another folder", json!({"indexBuild": "building", "root": "/other"}), Some(Err(NoIndex)), StatusGap::Read),
        ("note for no folder", json!({"indexBuild": "building"}), Some(Err(Incomplete("ccting status left out: root".into()))), StatusGap::Unread),
    ];
    let mut failures = Vec::new();
    for (name, status, expected, expected_gap) in cases {
        let (answer, gap, _, _) = parse_status(Some(0), &status.to_string(), "", Path::new("/r"));
        let matches = match &expected {
            Some(expected) => answer == *expected,
            None => matches!(&answer, Err(Incomplete(why)) if why.starts_with("ccting status gave a state Jin does not know: ")),
        };
        if !matches || gap != expected_gap {
            failures.push(format!("{name}: expected {expected:?} {expected_gap:?} (None means an unknown form), got {answer:?} {gap:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn status_counts_only_staleness_that_hides_nothing_else() {
    let status = |pending: u64, files: u64| json!({
        "initialized": true, "version": "1.1.6", "projectPath": "/r", "rebuildInProgress": false,
        "pendingChanges": {"added": pending, "modified": 0, "removed": 0},
        "index": {"state": "complete", "reindexRecommended": false, "filesNeedingReindex": files}
    });
    let mut every_kind = status(1, 0);
    every_kind["pendingChanges"] = json!({"added": 1, "modified": 2, "removed": 3});
    let mut recommended = status(2, 0);
    recommended["index"]["reindexRecommended"] = json!(true);
    let mut failed = status(2, 0);
    failed["index"]["state"] = json!("failed");
    let mut partial_layer = status(2, 0);
    partial_layer["layerBuild"] = json!({"state": "partial"});
    let mut unknown_sync = status(2, 0);
    unknown_sync["indexSync"] = json!({"state": "building"});
    let mut late_files = status(2, 0);
    late_files["notReadInTime"] = json!(["filesNeedingReindex"]);
    let cases = [
        ("ready", status(0, 0).to_string(), 0),
        ("every pending kind", every_kind.to_string(), 6),
        ("files needing reindex", status(0, 4).to_string(), 4),
        ("more files than pending", status(2, 5).to_string(), 5),
        ("more pending than files", status(5, 2).to_string(), 5),
        ("reindex recommended", recommended.to_string(), u64::MAX),
        ("failed index", failed.to_string(), u64::MAX),
        ("partial layer", partial_layer.to_string(), u64::MAX),
        ("unknown sync state", unknown_sync.to_string(), u64::MAX),
        ("late file count", late_files.to_string(), u64::MAX),
        ("not an object", "[]".into(), u64::MAX),
        ("plain text", "all good".into(), u64::MAX),
    ];
    let mut failures = Vec::new();
    for (name, stdout, expected) in cases {
        let actual = parse_status(Some(0), &stdout, "", Path::new("/r")).2;
        if actual != expected {
            failures.push(format!("{name}: expected {expected}, got {actual}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
