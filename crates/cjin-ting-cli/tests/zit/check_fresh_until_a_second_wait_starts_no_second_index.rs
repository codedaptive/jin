// codechi:test zit
#![cfg(unix)]
#![allow(unused_imports)]

use crate::common;

use cjin_ting::{NotReady, TestFile, Ting, TingError};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn a_second_wait_starts_no_second_index() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
case "$1" in
  --version) echo '1.1.6 (abc)' ;;
  index) echo index >> "$DIR/index-calls" ;;
  sync) echo sync >> "$DIR/sync-calls" ;;
  status)
    echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}' ;;
  tests)
    echo tests >> "$DIR/tests-calls"
    echo '{"tests":[],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"indexing files"}]}}' ;;
  *) exit 9 ;;
esac
"#).with_question_bound(Duration::from_secs(5));
    let stale = NotReady::Stale("reindex recommended".into());
    assert_eq!(ting.await_ready(Instant::now() + Duration::from_secs(2), &BTreeSet::new()), Err(stale.clone()));
    common::settled(dir.path());
    assert_eq!(std::fs::read_to_string(dir.path().join("index-calls")).unwrap().lines().count(), 1);
    assert_eq!(ting.await_ready(Instant::now() + Duration::from_secs(2), &BTreeSet::new()), Err(stale.clone()));
    common::settled(dir.path());
    assert_eq!(std::fs::read_to_string(dir.path().join("index-calls")).unwrap().lines().count(), 1);
    assert_eq!(ting.test_files(&BTreeSet::new()), Err(TingError::NotReady(stale)));
    common::settled(dir.path());
    assert_eq!(std::fs::read_to_string(dir.path().join("index-calls")).unwrap().lines().count(), 1);
    assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap_or_default().lines().count(), 0);
    assert_eq!(std::fs::read_to_string(dir.path().join("tests-calls")).unwrap().lines().count(), 1);
}

