// codechi:test zit
#![cfg(unix)]
mod common;

use cjin_ting::{NotReady, Ting, TingError};
use cjin_ting_cli::CliTing;
use std::time::Duration;

#[test]
fn incomplete_tests_answer_at_once_when_nothing_is_in_flight() {
    let cases = [
        ("layerBuild built", r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}"#),
        ("pending changes", r#"{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{"added":3,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}"#),
    ];
    let mut failures = Vec::new();
    for (name, status) in cases {
        let dir = tempfile::tempdir().unwrap();
        let program = common::script(dir.path(), &format!(r#"
DIR={:?}
case "$1" in
  --version) [ "$#" = 1 ] || exit 9; echo '1.1.6 (abc)' ;;
  tests) [ "$#" = 4 ] && [ "$2" = --json ] && [ "$3" = -p ] && [ "$4" = "$DIR" ] || exit 9; echo x >> "$DIR/tests-calls"; echo '{{"tests":[],"completeness":{{"complete":false,"reasons":[{{"kind":"incomplete-index","detail":"indexing files"}}]}}}}' ;;
  status) [ "$#" = 3 ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9; echo '{status}' ;;
  *) exit 9 ;;
esac
"#, dir.path()));
        let ting = CliTing::new(program, dir.path()).with_question_bound(Duration::from_secs(3));
        let actual = ting.test_files();
        let count = std::fs::read_to_string(dir.path().join("tests-calls")).unwrap().lines().count();
        let expected = Err(TingError::NotReady(NotReady::Incomplete("incomplete-index: indexing files".into())));
        if actual != expected || count != 1 {
            failures.push(format!("{name}: expected {expected:?}, calls 1; got {actual:?}, calls {count}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
