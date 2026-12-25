// codechi:test zit
#![cfg(unix)]
use crate::common;

use cjin_ting::{NotReady, NotYetWhy, TestFile, Ting, TingError};
use std::time::Duration;

#[test]
fn stale_incomplete_tests_catch_up_once() {
    let full = r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}"#;
    let pending = r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":3,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}"#;
    let files_needing_reindex = r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5},"layerBuild":{"state":"built"}}"#;
    let recommended = r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}"#;
    let cases = [
        ("pending changes", pending, "sync", "index", false),
        ("files needing reindex", files_needing_reindex, "sync", "index", false),
        ("reindex recommended", recommended, "index", "sync", false),
        ("retried ask never answers", pending, "sync", "index", true),
    ];
    let mut failures = Vec::new();
    for (name, stale, verb, wrong, silent_retry) in cases {
        let dir = tempfile::tempdir().unwrap();
        let full = common::status_for_top(full, dir.path());
        let stale = common::status_for_top(stale, dir.path());
        let program = common::scripted_ting(dir.path(), &format!(r#"
case "$1" in
  --version) [ "$#" = 1 ] || exit 9; echo '1.1.6 (abc)' ;;
  tests)
    [ "$#" = 4 ] && [ "$2" = --json ] && [ "$3" = -p ] && [ "$4" = "$DIR" ] || exit 9
    echo x >> "$DIR/tests-calls"
    if [ "$(wc -l < "$DIR/tests-calls")" -gt 1 ]; then
        if {silent_retry}; then exec sleep 30; fi
        while [ ! -f "$DIR/{verb}-calls" ]; do sleep 0.01; done
    fi
    if [ -f "$DIR/{verb}-calls" ]; then
        echo '{{"tests":[{{"path":"tests/stale.rs"}}],"completeness":{{"complete":true}}}}'
    else
        echo '{{"tests":[],"completeness":{{"complete":false,"reasons":[{{"kind":"incomplete-index","detail":"indexing files"}}]}}}}'
    fi ;;
  status)
    [ "$#" = 3 ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9
    if [ -f "$DIR/{verb}-calls" ]; then echo '{full}'; else echo '{stale}'; fi ;;
  checkpoint)
    [ "$#" = 3 ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9
    if [ -f "$DIR/synced" ]; then echo '{{"fresh":true,"pending":0}}'; else echo '{{"fresh":false,"pending":1}}'; fi ;;
  sync)
    printf 'sync\n' >> "$DIR/sync-calls"
    touch "$DIR/synced" ;;
  index) printf 'index\n' >> "$DIR/index-calls"; exit 0 ;;
  *) exit 9 ;;
esac
"#)).with_catch_up(Duration::from_secs(10));
        let program = if silent_retry { program.with_question_bound(Duration::from_secs(2)) } else { program };
        let actual = program.test_files(&std::collections::BTreeSet::new());
        let expected = if silent_retry {
            Err(TingError::NotReady(NotReady::NotYet(NotYetWhy::Building)))
        } else {
            Ok(vec![TestFile::new("tests/stale.rs")])
        };
        let tests_calls = std::fs::read_to_string(dir.path().join("tests-calls")).unwrap_or_default().lines().count();
        let catch_up_calls = std::fs::read_to_string(dir.path().join(format!("{verb}-calls"))).unwrap_or_default().lines().count();
        let wrong_ran = dir.path().join(format!("{wrong}-calls")).exists();
        if actual != expected || catch_up_calls != 1 || wrong_ran || tests_calls != 2 {
            failures.push(format!("{name}: expected {expected:?}, one {verb}, no {wrong}; got {actual:?}, {catch_up_calls} {verb} calls, wrong ran {wrong_ran}, {tests_calls} tests calls"));
        }
    }

    let dir = tempfile::tempdir().unwrap();
    let program = common::scripted_ting(dir.path(), r#"
case "$1" in
  --version) [ "$#" = 1 ] || exit 9; echo '1.1.6 (abc)' ;;
  tests)
    [ "$#" = 4 ] && [ "$2" = --json ] && [ "$3" = -p ] && [ "$4" = "$DIR" ] || exit 9
    echo x >> "$DIR/tests-calls"
    echo '{"tests":[],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"indexing files"}]}}' ;;
  status)
    [ "$#" = 3 ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9
    printf '{"initialized":true,"version":"1.1.6","projectPath":"%s","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}\n' "$DIR" ;;
  checkpoint)
    [ "$#" = 3 ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9
    echo '{"fresh":false,"pending":1}' ;;
  sync) printf 'sync\n' >> "$DIR/sync-calls"; exit 0 ;;
  index) printf 'index\n' >> "$DIR/index-calls"; exit 0 ;;
  *) exit 9 ;;
esac
"#).with_question_bound(Duration::from_secs(2));
    let actual = program.test_files(&std::collections::BTreeSet::new());
    let expected = Err(TingError::NotReady(NotReady::NotYet(NotYetWhy::Building)));
    let tests_calls = std::fs::read_to_string(dir.path().join("tests-calls")).unwrap_or_default().lines().count();
    let index_calls = std::fs::read_to_string(dir.path().join("index-calls")).unwrap_or_default().lines().count();
    let sync_ran = dir.path().join("sync-calls").exists();
    if actual != expected || index_calls != 1 || sync_ran || tests_calls < 2 {
        failures.push(format!("persistent stale: expected {expected:?}, one index, no sync, at least two tests calls; got {actual:?}, {index_calls} index calls, sync ran {sync_ran}, {tests_calls} tests calls"));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
