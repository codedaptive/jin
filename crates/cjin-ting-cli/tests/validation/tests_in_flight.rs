// codechi:test validation
#![cfg(unix)]

use crate::common;

use cjin_ting::{NotReady, NotYetWhy, TestFile, Ting, TingError};
use std::time::Duration;

#[test]
fn incomplete_tests_start_index_after_sync_when_recommended() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
case "$1" in
  --version) echo '1.1.6 (abc)' ;;
  checkpoint)
    if [ -f "$DIR/synced" ]; then echo '{"pending":0,"fresh":true}';
    else echo '{"pending":1,"fresh":false}'; exit 3; fi ;;
  sync) echo x >> "$DIR/sync-calls"; touch "$DIR/synced" ;;
  index) echo x >> "$DIR/index-calls"; touch "$DIR/indexed" ;;
  tests)
    echo x >> "$DIR/tests-calls"
    if [ -f "$DIR/indexed" ]; then
      echo '{"tests":[{"path":"tests/example.rs","level":"zit"}],"completeness":{"complete":true,"reasons":[]}}'
    else echo '{"tests":[],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"indexing files"}]}}'; fi ;;
  status)
    if [ -f "$DIR/synced" ]; then
      echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}'
    else echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":1,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}'; fi ;;
  *) exit 9 ;;
esac
"#).with_question_bound(Duration::from_secs(2));
    let result = ting.test_files(&std::collections::BTreeSet::new());
    let count = |file: &str| std::fs::read_to_string(dir.path().join(file)).unwrap_or_default().lines().count();
    assert_eq!(
        (result, count("sync-calls"), count("index-calls")),
        (Ok(vec![TestFile { path: "tests/example.rs".into(), level: Some("zit".into()) }]), 1, 1)
    );
    assert!(count("tests-calls") >= 3);
}

#[test]
fn incomplete_tests_are_asked_again_while_work_is_in_flight() {
    let full = r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}"#;
    let late = r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"},"notReadInTime":["pendingChanges"]}"#;
    let failed = r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"failed"}}"#;
    let unknown_layer = full.replace(r#""state":"built""#, r#""state":"building""#);
    let partial_layer = full.replace(r#""state":"built""#, r#""state":"partial""#);
    let partial_rebuilding = partial_layer.replace(r#""rebuildInProgress":false"#, r#""rebuildInProgress":true"#);
    let cases = [
        ("layerBuild running", r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"running"}}"#, 0, true),
        ("layerBuild queued", r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"queued"}}"#, 0, true),
        ("layerBuild waiting", r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"waiting"}}"#, 0, true),
        ("layerBuild unknown state", unknown_layer.as_str(), 0, true),
        ("layerBuild partial idle", partial_layer.as_str(), 0, false),
        ("layerBuild partial rebuilding", partial_rebuilding.as_str(), 0, true),
        ("indexSync running", r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"indexSync":{"state":"running"}}"#, 0, true),
        ("indexSync queued", r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"indexSync":{"state":"queued"}}"#, 0, true),
        ("indexJob rebuildingOrRemoving", r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"indexJob":"rebuildingOrRemoving"}"#, 0, true),
        ("indexBuild exit 75", r#"{"indexBuild":"building","root":"/work","message":"building"}"#, 75, true),
        ("late pendingChanges", late, 0, true),
        ("partial index with late pendingChanges", r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"index":{"state":"partial","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["pendingChanges"]}"#, 0, true),
        ("status exit 1", full, 1, true),
        ("short status", r#"{"initialized":true,"index":{"state":"complete"}}"#, 0, false),
        ("sync missing state", r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"indexSync":{}}"#, 0, false),
        ("sync late state", r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"indexSync":{},"notReadInTime":["indexSync"]}"#, 0, true),
        ("layerBuild failed", failed, 0, false),
    ];
    let mut failures = Vec::new();
    for (name, status, exit, retry) in cases {
        let dir = tempfile::tempdir().unwrap();
        let status = common::status_for_top(status, dir.path());
        let ting = common::scripted_ting(dir.path(), &format!(r#"
case "$1" in
  --version) [ "$#" = 1 ] || exit 9; echo '1.1.6 (abc)' ;;
  tests)
    [ "$#" = 4 ] && [ "$2" = --json ] && [ "$3" = -p ] && [ "$4" = "$DIR" ] || exit 9
    echo x >> "$DIR/tests-calls"
    if [ "$(wc -l < "$DIR/tests-calls")" -le 1 ]; then
      echo '{{"tests":[],"completeness":{{"complete":false,"reasons":[{{"kind":"incomplete-index","detail":"indexing files"}}]}}}}'
    else
      echo '{{"tests":[{{"path":"tests/example.rs","level":"zit"}}],"completeness":{{"complete":true,"reasons":[]}}}}'
    fi ;;
  status) [ "$#" = 3 ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9; echo '{status}'; exit {exit} ;;
  *) exit 9 ;;
esac
"#));
        let actual = ting.test_files(&std::collections::BTreeSet::new());
        let (expected, calls) = if retry {
            (Ok(vec![TestFile { path: "tests/example.rs".into(), level: Some("zit".into()) }]), 2)
        } else {
            (Err(TingError::NotReady(NotReady::Incomplete("incomplete-index: indexing files".into()))), 1)
        };
        let count = std::fs::read_to_string(dir.path().join("tests-calls")).unwrap().lines().count();
        if actual != expected || count != calls {
            failures.push(format!("{name}: expected {expected:?}, calls {calls}; got {actual:?}, calls {count}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn incomplete_tests_when_a_re_ask_runs_out() {
    let cases = [
        ("building", r#"{"indexBuild":"building","root":"/work","message":"building"}"#, 75,
            Err(TingError::NotReady(NotReady::NotYet(NotYetWhy::Building)))),
        ("indexSync unknown state", r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"indexSync":{"state":"building"}}"#, 0,
            Err(TingError::NotReady(NotReady::NotYet(NotYetWhy::Building)))),
        ("queued place 4", r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"queued","queuePlace":4}}"#, 0,
            Err(TingError::NotReady(NotReady::NotYet(NotYetWhy::Queued(4))))),
    ];
    let mut failures = Vec::new();
    for (name, status, exit, expected) in cases {
        let dir = tempfile::tempdir().unwrap();
        let status = common::status_for_top(status, dir.path());
        let ting = common::scripted_ting(dir.path(), &format!(r#"
case "$1" in
  --version) [ "$#" = 1 ] || exit 9; echo '1.1.6 (abc)' ;;
  tests)
    [ "$#" = 4 ] && [ "$2" = --json ] && [ "$3" = -p ] && [ "$4" = "$DIR" ] || exit 9
    echo x >> "$DIR/tests-calls"
    if [ "$(wc -l < "$DIR/tests-calls")" -gt 1 ]; then sleep 30; fi
    echo '{{"tests":[],"completeness":{{"complete":false,"reasons":[{{"kind":"incomplete-index","detail":"indexing files"}}]}}}}' ;;
  status) [ "$#" = 3 ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9; echo '{status}'; exit {exit} ;;
  *) exit 9 ;;
esac
"#)).with_question_bound(Duration::from_secs(3));
        let actual = ting.test_files(&std::collections::BTreeSet::new());
        let count = std::fs::read_to_string(dir.path().join("tests-calls")).unwrap().lines().count();
        if actual != expected || count != 2 {
            failures.push(format!("{name}: expected {expected:?}, calls 2; got {actual:?}, calls {count}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn incomplete_tests_stay_incomplete_when_nothing_is_in_flight() {
    let full = r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}"#;
    let pending = r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":3,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}"#;
    let cases = [
        ("layerBuild built", full, Some(1), 0, 60),
        ("pending changes, idle until question bound", pending, None, 1, 2),
    ];
    let mut failures = Vec::new();
    for (name, status, tests_calls, sync_calls, bound) in cases {
        let dir = tempfile::tempdir().unwrap();
        let status = common::status_for_top(status, dir.path());
        let full = common::status_for_top(full, dir.path());
        let ting = common::scripted_ting(dir.path(), &format!(r#"
case "$1" in
  --version) [ "$#" = 1 ] || exit 9; echo '1.1.6 (abc)' ;;
  tests)
    [ "$#" = 4 ] && [ "$2" = --json ] && [ "$3" = -p ] && [ "$4" = "$DIR" ] || exit 9
    echo x >> "$DIR/tests-calls"
    echo '{{"tests":[],"completeness":{{"complete":false,"reasons":[{{"kind":"incomplete-index","detail":"indexing files"}}]}}}}' ;;
  status)
    [ "$#" = 3 ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9
    if [ -f "$DIR/synced" ]; then echo '{full}'; else echo '{status}'; fi ;;
  checkpoint)
    [ "$#" = 3 ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9
    if [ -f "$DIR/synced" ]; then echo '{{"fresh":true,"pending":0}}'; else echo '{{"fresh":false,"pending":3}}'; fi ;;
  sync) echo x >> "$DIR/sync-calls"; touch "$DIR/synced" ;;
  *) exit 9 ;;
esac
"#)).with_question_bound(Duration::from_secs(bound));
        let actual = ting.test_files(&std::collections::BTreeSet::new());
        let expected = Err(TingError::NotReady(NotReady::Incomplete("incomplete-index: indexing files".into())));
        let asked = std::fs::read_to_string(dir.path().join("tests-calls")).unwrap().lines().count();
        let synced = std::fs::read_to_string(dir.path().join("sync-calls")).unwrap_or_default().lines().count();
        let tests_match = tests_calls.map_or(asked > 2 && asked <= 10, |count| asked == count);
        if actual != expected || !tests_match || synced != sync_calls {
            failures.push(format!(
                "{name}: expected {expected:?}, tests calls {tests_calls:?} (None means > 2 and at most 10), {sync_calls} sync calls; got {actual:?}, {asked} tests calls, {synced} sync calls"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn incomplete_tests_after_catch_up_follow_later_status() {
    let full = r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}"#;
    let pending = r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":3,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}"#;
    let cases = [
        ("idle before work completes", "none", Ok(vec![TestFile { path: "tests/example.rs".into(), level: Some("zit".into()) }]), Some(3)),
        ("idle after work shown", "running", Err(TingError::NotReady(NotReady::Incomplete("incomplete-index: indexing files".into()))), Some(3)),
        ("idle after queued without place", "queued", Err(TingError::NotReady(NotReady::Incomplete("incomplete-index: indexing files".into()))), Some(3)),
        ("failed layer after sync", "failed-layer", Err(TingError::NotReady(NotReady::Incomplete("incomplete-index: indexing files".into()))), None),
        ("failed index after sync", "failed-index", Err(TingError::NotReady(NotReady::Incomplete("incomplete-index: indexing files".into()))), None),
    ];
    let mut failures = Vec::new();
    for (name, show_work, expected, expected_count) in cases {
        let dir = tempfile::tempdir().unwrap();
        let full = common::status_for_top(full, dir.path());
        let pending = common::status_for_top(pending, dir.path());
        let ting = common::scripted_ting(dir.path(), &format!(r#"
case "$1" in
  --version) [ "$#" = 1 ] || exit 9; echo '1.1.6 (abc)' ;;
  tests)
    [ "$#" = 4 ] && [ "$2" = --json ] && [ "$3" = -p ] && [ "$4" = "$DIR" ] || exit 9
    echo x >> "$DIR/tests-calls"
    if [ "{show_work}" = none ] && [ "$(wc -l < "$DIR/tests-calls")" -gt 2 ]; then
      echo '{{"tests":[{{"path":"tests/example.rs","level":"zit"}}],"completeness":{{"complete":true,"reasons":[]}}}}'
    else
      echo '{{"tests":[],"completeness":{{"complete":false,"reasons":[{{"kind":"incomplete-index","detail":"indexing files"}}]}}}}'
    fi ;;
  status)
    [ "$#" = 3 ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9
    if [ ! -f "$DIR/synced" ]; then echo '{pending}'
    else
      echo x >> "$DIR/status-after-sync"
      if [ "{show_work}" = failed-layer ]; then echo '{{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{{"added":0,"modified":0,"removed":0}},"rebuildInProgress":false,"index":{{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}},"layerBuild":{{"state":"failed"}}}}'; exit 0; fi
      if [ "{show_work}" = failed-index ]; then echo '{{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{{"added":0,"modified":0,"removed":0}},"rebuildInProgress":false,"index":{{"state":"failed","reindexRecommended":false,"filesNeedingReindex":0}},"layerBuild":{{"state":"built"}}}}'; exit 0; fi
      if [ "$(wc -l < "$DIR/status-after-sync")" -eq 1 ]; then
        if [ "{show_work}" = running ]; then echo '{{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{{"added":0,"modified":0,"removed":0}},"rebuildInProgress":false,"index":{{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}},"layerBuild":{{"state":"running"}}}}'; exit 0; fi
        if [ "{show_work}" = queued ]; then printf '{{"indexBuild":"queued","root":"%s"}}\n' "$DIR"; exit 75; fi
      fi
      echo '{full}'
    fi ;;
  checkpoint)
    [ "$#" = 3 ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9
    if [ -f "$DIR/synced" ]; then echo '{{"fresh":true,"pending":0}}'; else echo '{{"fresh":false,"pending":3}}'; fi ;;
  sync) echo x >> "$DIR/sync-calls"; touch "$DIR/synced" ;;
  *) exit 9 ;;
esac
"#));
        let actual = ting.test_files(&std::collections::BTreeSet::new());
        let asked = std::fs::read_to_string(dir.path().join("tests-calls")).unwrap().lines().count();
        let synced = std::fs::read_to_string(dir.path().join("sync-calls")).unwrap_or_default().lines().count();
        if actual != expected || !expected_count.map_or(asked > 2, |count| asked == count) || synced != 1 {
            failures.push(format!("{name}: expected {expected:?}, tests calls {expected_count:?} (None means > 2), 1 sync call; got {actual:?}, {asked} tests calls, {synced} sync calls"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
