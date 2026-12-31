// codechi:test zit
#![cfg(unix)]
#![allow(unused_imports)]

use crate::common;

use cjin_ting::{NotReady, TestFile, Ting, TingError};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn a_failed_checkpoint_during_a_listing_catch_up_is_failed() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
case "$1" in
  --version) echo '1.1.6 (abc)' ;;
  tests)
    echo tests >> "$DIR/tests-calls"
    echo '{"tests":[],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"indexing files"}]}}' ;;
  status) echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":1,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}' ;;
  checkpoint) echo checkpoint >> "$DIR/checkpoint-calls"; echo boom >&2; exit 4 ;;
  sync) echo sync >> "$DIR/sync-calls" ;;
  *) exit 9 ;;
esac
"#).with_deadline(Some(Instant::now() + Duration::from_secs(10)))
        .with_question_bound(Duration::from_secs(3));
    let answer = ting.test_files(&BTreeSet::new());
    common::settled(dir.path());
    assert_eq!(answer, Err(TingError::NotReady(NotReady::Failed("exit status: 4: boom".into()))));
    assert_eq!(std::fs::read_to_string(dir.path().join("checkpoint-calls")).unwrap(), "checkpoint\n");
    assert!(!dir.path().join("sync-calls").exists());
    assert_eq!(std::fs::read_to_string(dir.path().join("tests-calls")).unwrap(), "tests\n");
}

