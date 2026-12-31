// codechi:test zut
use crate::reindex::reindex;
use cjin_ting::NotReady::{NoIndex, Stale};
use serde_json::json;

#[test]
fn reindex_reads_each_part() {
    let cases = [
        (json!({"rebuildInProgress":false,"index":{"filesNeedingReindex":5,"reindexRecommended":true}}), vec!["reindexRecommended"], Err((Stale("files needing reindexing: 5".into()), vec!["index.filesNeedingReindex 5".into()]))),
        (json!({"rebuildInProgress":false,"index":{"filesNeedingReindex":5,"reindexRecommended":true}}), vec!["filesNeedingReindex"], Err((Stale("reindex recommended".into()), vec!["index.reindexRecommended true".into()]))),
        (json!({"rebuildInProgress":false,"index":{"filesNeedingReindex":5,"reindexRecommended":true}}), vec!["filesNeedingReindex", "reindexRecommended"], Err((NoIndex, vec![]))),
        (json!({"rebuildInProgress":false,"index":{"filesNeedingReindex":5,"reindexRecommended":false}}), vec!["rebuildInProgress"], Err((Stale("files needing reindexing: 5".into()), vec!["index.filesNeedingReindex 5".into()]))),
        (json!({"rebuildInProgress":false,"index":{"filesNeedingReindex":0,"reindexRecommended":false}}), vec![], Ok(())),
        (json!({"rebuildInProgress":false,"index":{"filesNeedingReindex":"x","reindexRecommended":true}}), vec![], Err((NoIndex, vec![]))),
        (json!({"rebuildInProgress":false,"index":{"filesNeedingReindex":5,"reindexRecommended":true}}), vec![], Err((Stale("files needing reindexing: 5".into()), vec!["index.filesNeedingReindex 5".into(), "index.reindexRecommended true".into()]))),
    ];
    let mut failures = Vec::new();
    for (status, late, expected) in cases {
        let actual = reindex(&status, &late, || NoIndex);
        if actual != expected {
            failures.push(format!("{status}, late {late:?}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
