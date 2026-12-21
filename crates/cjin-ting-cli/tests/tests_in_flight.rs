// codechi:test zit
#![cfg(unix)]

use cjin_ting::{NotReady, NotYetWhy, TestFile, Ting, TingError};
use cjin_ting_cli::CliTing;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::Duration;

fn scripted_ting(dir: &Path, body: &str) -> CliTing {
    let script = dir.join("ccting");
    std::fs::write(&script, format!("#!/bin/sh\nDIR={dir:?}\n{body}\n")).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    CliTing::new(script, dir)
}

#[test]
fn incomplete_tests_report_builds_in_flight() {
    let full = r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}"#;
    let late = r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"},"notReadInTime":["pendingChanges"]}"#;
    let failed = r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"failed"}}"#;
    let cases = [
        ("layerBuild running", r#"{"layerBuild":{"state":"running"}}"#, 0, true),
        ("layerBuild queued", r#"{"layerBuild":{"state":"queued"}}"#, 0, true),
        ("layerBuild waiting", r#"{"layerBuild":{"state":"waiting"}}"#, 0, true),
        ("indexSync running", r#"{"indexSync":{"state":"running"}}"#, 0, true),
        ("indexSync queued", r#"{"indexSync":{"state":"queued"}}"#, 0, true),
        ("indexJob rebuildingOrRemoving", r#"{"indexJob":"rebuildingOrRemoving"}"#, 0, true),
        ("indexBuild exit 75", r#"{"indexBuild":"building","root":"/work","message":"building"}"#, 75, true),
        ("late pendingChanges", late, 0, true),
        ("status exit 1", full, 1, true),
        ("short status", r#"{"initialized":true,"index":{"state":"complete"}}"#, 0, true),
        ("layerBuild failed", failed, 0, false),
        ("layerBuild built", full, 0, false),
        ("pending changes", r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":3,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}"#, 0, false),
    ];
    let mut failures = Vec::new();
    for (name, status, exit, retry) in cases {
        let dir = tempfile::tempdir().unwrap();
        let ting = scripted_ting(dir.path(), &format!(r#"
case "$1" in
  --version) [ "$#" = 1 ] || exit 9; echo '1.1.6 (abc)' ;;
  tests) [ "$#" = 4 ] && [ "$2" = --json ] && [ "$3" = -p ] && [ "$4" = "$DIR" ] || exit 9; echo x >> "$DIR/tests-calls"; echo '{{"tests":[],"completeness":{{"complete":false,"reasons":[{{"kind":"incomplete-index","detail":"indexing files"}}]}}}}' ;;
  status) [ "$#" = 3 ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9; echo '{status}'; exit {exit} ;;
  *) exit 9 ;;
esac
"#)).with_question_bound(Duration::from_secs(1));
        let actual = ting.test_files();
        let expected = if retry {
            Err(TingError::NotReady(NotReady::NotYet(NotYetWhy::Building)))
        } else {
            Err(TingError::NotReady(NotReady::Incomplete("incomplete-index: indexing files".into())))
        };
        let count = std::fs::read_to_string(dir.path().join("tests-calls")).unwrap().lines().count();
        if actual != expected || (retry && count < 2) || (!retry && count != 1) {
            failures.push(format!("{name}: expected {expected:?}, retry {retry}; got {actual:?}, calls {count}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn incomplete_tests_still_building_when_a_re_ask_runs_out() {
    let dir = tempfile::tempdir().unwrap();
    let ting = scripted_ting(dir.path(), r#"
case "$1" in
  --version) [ "$#" = 1 ] || exit 9; echo '1.1.6 (abc)' ;;
  tests)
    [ "$#" = 4 ] && [ "$2" = --json ] && [ "$3" = -p ] && [ "$4" = "$DIR" ] || exit 9
    echo x >> "$DIR/tests-calls"
    if [ "$(wc -l < "$DIR/tests-calls")" -gt 1 ]; then sleep 30; fi
    echo '{"tests":[],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"indexing files"}]}}' ;;
  status) [ "$#" = 3 ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9; echo '{"indexBuild":"building","root":"/work","message":"building"}'; exit 75 ;;
  *) exit 9 ;;
esac
"#).with_question_bound(Duration::from_secs(3));
    let actual = ting.test_files();
    assert_eq!(std::fs::read_to_string(dir.path().join("tests-calls")).unwrap().lines().count(), 2);
    assert_eq!(actual, Err(TingError::NotReady(NotReady::NotYet(NotYetWhy::Building))));
}

#[test]
fn incomplete_tests_answer_once_complete() {
    let dir = tempfile::tempdir().unwrap();
    let ting = scripted_ting(dir.path(), r#"
case "$1" in
  --version) echo '1.1.6 (abc)' ;;
  tests)
    echo x >> "$DIR/tests-calls"
    if [ "$(wc -l < "$DIR/tests-calls")" -eq 1 ]; then
      echo '{"tests":[],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"indexing files"}]}}'
    else
      echo '{"tests":[{"path":"tests/example.rs","level":"zit"}],"completeness":{"complete":true,"reasons":[]}}'
    fi ;;
  status) echo '{"indexBuild":"building","root":"/work","message":"building"}'; exit 75 ;;
  *) exit 9 ;;
esac
"#).with_question_bound(Duration::from_secs(1));
    assert_eq!(ting.test_files(), Ok(vec![TestFile { path: "tests/example.rs".into(), level: Some("zit".into()) }]));
    assert_eq!(std::fs::read_to_string(dir.path().join("tests-calls")).unwrap().lines().count(), 2);
}
