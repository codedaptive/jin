// codechi:test zut
use crate::calls_for_catch_up::calls_for_catch_up;
use cjin_ting::NotReady::Stale;
use serde_json::json;

#[test]
fn calls_for_catch_up_answers() {
    let cases = [
        (json!({"pendingChanges":{"added":1,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"filesNeedingReindex":5,"reindexRecommended":false}}), vec![], Some(Stale("pending changes: 1 added, 0 modified, 0 removed".into()))),
        (json!({"pendingChanges":{"added":1,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"filesNeedingReindex":5,"reindexRecommended":false}}), vec!["pendingChanges"], Some(Stale("files needing reindexing: 5".into()))),
        (json!({"pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"filesNeedingReindex":5,"reindexRecommended":true}}), vec!["reindexRecommended"], Some(Stale("files needing reindexing: 5".into()))),
        (json!({"pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"filesNeedingReindex":5,"reindexRecommended":true}}), vec!["filesNeedingReindex"], Some(Stale("reindex recommended".into()))),
        (json!({"pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"filesNeedingReindex":5,"reindexRecommended":true}}), vec!["filesNeedingReindex", "reindexRecommended"], None),
        (json!({"pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"filesNeedingReindex":0,"reindexRecommended":false}}), vec![], None),
    ];
    let mut failures = Vec::new();
    for (status, late, expected) in cases {
        let actual = calls_for_catch_up(&status, &late);
        if actual != expected {
            failures.push(format!("{status}, late {late:?}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
