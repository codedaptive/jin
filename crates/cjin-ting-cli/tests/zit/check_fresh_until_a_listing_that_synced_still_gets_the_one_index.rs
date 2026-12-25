// codechi:test zit
#![cfg(unix)]
#![allow(unused_imports)]

use crate::common;

use cjin_ting::{NotReady, TestFile, Ting, TingError};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn a_listing_that_synced_still_gets_the_one_index() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
case "$1" in
  --version) echo '1.1.6 (abc)' ;;
  tests)
    echo tests >> "$DIR/tests-calls"
    if [ "$(wc -l < "$DIR/tests-calls")" -ge 3 ]; then
      while [ ! -f "$DIR/index-calls" ]; do sleep 0.01; done
    fi
    if [ -f "$DIR/index-calls" ]; then
      echo '{"tests":[{"path":"tests/x.rs"}],"completeness":{"complete":true}}'
    else
      echo '{"tests":[],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"indexing files"}]}}'
    fi ;;
  status)
    if [ ! -f "$DIR/synced" ]; then
      echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":1,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}'
    elif [ ! -f "$DIR/index-calls" ]; then
      echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}'
    else
      echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}'
    fi ;;
  checkpoint)
    if [ -f "$DIR/synced" ]; then echo '{"pending":0,"fresh":true}'
    else echo '{"pending":1,"fresh":false}'; exit 3; fi ;;
  sync) echo sync >> "$DIR/sync-calls"; touch "$DIR/synced" ;;
  index) echo index >> "$DIR/index-calls" ;;
  *) exit 9 ;;
esac
"#).with_deadline(Some(Instant::now() + Duration::from_secs(10)))
        .with_question_bound(Duration::from_secs(3));
    let answer = ting.test_files(&BTreeSet::new());
    common::settled(dir.path());
    assert_eq!(answer, Ok(vec![TestFile::new("tests/x.rs")]));
    assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap(), "sync\n");
    assert_eq!(std::fs::read_to_string(dir.path().join("index-calls")).unwrap(), "index\n");
    assert_eq!(std::fs::read_to_string(dir.path().join("tests-calls")).unwrap(), "tests\ntests\ntests\n");
}

