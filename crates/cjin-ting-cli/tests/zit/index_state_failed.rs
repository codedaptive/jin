// codechi:test zit
#![cfg(unix)]
use crate::common;

use cjin_ting::{NotReady, Ting, TingError};
use cjin_ting_cli::CliTing;
use std::time::Duration;

#[test]
fn index_state_failed_answers_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let program = common::script(dir.path(), &format!(r#"
DIR={:?}
case "$1" in
  --version) [ "$#" = 1 ] || exit 9; echo '1.1.6 (abc)' ;;
  tests) [ "$#" = 4 ] && [ "$2" = --json ] && [ "$3" = -p ] && [ "$4" = "$DIR" ] || exit 9; echo x >> "$DIR/tests-calls"; echo '{{"tests":[],"completeness":{{"complete":false,"reasons":[{{"kind":"incomplete-index","detail":"indexing files"}}]}}}}' ;;
  status) [ "$#" = 3 ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9; echo x >> "$DIR/status-calls"; printf '{{"initialized":true,"version":"1.1.6","projectPath":"%s","pendingChanges":{{"added":0,"modified":0,"removed":0}},"rebuildInProgress":false,"index":{{"state":"failed","reindexRecommended":false,"filesNeedingReindex":0}},"layerBuild":{{"state":"built"}}}}\n' "$DIR" ;;
  *) exit 9 ;;
esac
"#, dir.path()));
    let ting = CliTing::new(program, dir.path()).with_question_bound(Duration::from_secs(3));
    assert_eq!(ting.test_files(&std::collections::BTreeSet::new()), Err(TingError::NotReady(NotReady::Incomplete("incomplete-index: indexing files".into()))));
    assert_eq!(std::fs::read_to_string(dir.path().join("tests-calls")).unwrap().lines().count(), 1);
    assert_eq!(std::fs::read_to_string(dir.path().join("status-calls")).unwrap().lines().count(), 1);
}
