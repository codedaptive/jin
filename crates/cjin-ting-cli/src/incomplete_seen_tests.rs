// codechi:test zut
#[allow(dead_code)]
#[path = "../tests/common/incomplete_seen/mod.rs"] mod incomplete_seen;

use incomplete_seen::{is_late, ready_fits, seen, Raw, Seen, READ};
use crate::{not_read_in_time::not_read_in_time, readiness::readiness, status_gap::StatusGap};
use cjin_ting::NotReady;
use serde_json::json;
use std::collections::BTreeSet;

#[test]
fn a_late_parent_name_is_not_left_out() {
    let mut failures = Vec::new();
    for (stdout, expected) in [
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["index"]}"#, Seen::Unknown),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete"},"notReadInTime":["index"]}"#, Seen::Unknown),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["index.state"]}"#, Seen::Unknown),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["indexSync"]}"#, Seen::Unreadable),
        (r#"{"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["index.reindexRecommended"]}"#, Seen::Unreadable),
    ] {
        let raw = Raw { code: Some(0), stdout: stdout.into(), stderr: String::new() };
        let actual = seen(&raw);
        if actual != expected {
            failures.push(format!("{stdout}: expected {expected:?}, got {actual:?}"));
        }
        if !ready_fits(actual, &Err(NotReady::Incomplete("x".into()))) {
            failures.push(format!("{stdout}: {actual:?} did not fit an incomplete answer"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn seen_fits_jins_readiness() {
    let mut failures = Vec::new();
    for (value, expected) in [
        (json!({"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}), Seen::Complete),
        (json!({"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"indexSync":{"state":"building"}}), Seen::Building),
        (json!({"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":2},"indexSync":{"state":"building"}}), Seen::Stale),
        (json!({"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"partial"},"indexSync":{"state":"building"}}), Seen::Building),
        (json!({"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}), Seen::Unreadable),
        (json!({"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["projectPath"]}), Seen::Unknown),
        (json!({"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{},"notReadInTime":["layerBuild"]}), Seen::Unreadable),
        (json!({"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{},"notReadInTime":["layerBuild.state"]}), Seen::Unreadable),
        (json!({"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"indexSync":{},"notReadInTime":["indexSync.state"]}), Seen::Unreadable),
        (json!({"initialized":true,"projectPath":"/r","version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"},"notReadInTime":["layerBuild.state"]}), Seen::Complete),
    ] {
        let stdout = value.to_string();
        let raw = Raw { code: Some(0), stdout: stdout.clone(), stderr: String::new() };
        let actual = seen(&raw);
        let answer = readiness(&value, &stdout, &mut StatusGap::Read).map_err(|(answer, _)| answer);
        if actual != expected {
            failures.push(format!("{stdout}: expected {expected:?}, got {actual:?}"));
        }
        if !ready_fits(expected, &answer) {
            failures.push(format!("{stdout}: expected {expected:?} did not fit {answer:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn late_check_agrees_with_jins_not_read_in_time() {
    const PATHS: [(&str, &str); 13] = [
        ("initialized", "initialized"), ("projectPath", "projectPath"), ("version", "version"),
        ("rebuildInProgress", "rebuildInProgress"), ("state", "index.state"),
        ("pendingChanges", "pendingChanges"), ("reindexRecommended", "index.reindexRecommended"),
        ("filesNeedingReindex", "index.filesNeedingReindex"), ("completeness", "completeness"),
        ("layerBuild", "layerBuild"), ("layerBuild.state", "layerBuild.state"),
        ("indexSync", "indexSync"), ("indexSync.state", "indexSync.state"),
    ];
    assert_eq!(READ.into_iter().collect::<BTreeSet<_>>(), PATHS[..9].iter().map(|(name, _)| *name).collect());
    let mut failures = Vec::new();
    for list in [
        vec![], vec!["index"], vec!["index.state"], vec!["state"], vec!["index.reindexRecommended"],
        vec!["filesNeedingReindex"], vec!["projectPath"], vec!["completeness"],
        vec!["initialized", "version", "rebuildInProgress", "pendingChanges"],
        vec!["layerBuild"], vec!["layerBuild.state"], vec!["layerBuild", "layerBuild.state"],
        vec!["indexSync"], vec!["indexSync.state"], vec!["indexSync", "indexSync.state"],
        vec!["layerBuild", "indexSync"], vec!["index", "layerBuild.state"],
        vec!["ind"], vec!["layer"], vec!["index.completeness"],
    ] {
        let value = json!({"notReadInTime": list});
        for (name, path) in PATHS {
            let jin = !not_read_in_time(&value, &[(name, path)]).unwrap().is_empty();
            let classifier = is_late(&value, name);
            if classifier != jin {
                failures.push(format!("{value}, {name}: classifier {classifier}, Jin {jin}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
