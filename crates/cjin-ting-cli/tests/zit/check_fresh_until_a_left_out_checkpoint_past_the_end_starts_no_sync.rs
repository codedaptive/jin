// codechi:test zit
#![cfg(unix)]
#![allow(unused_imports)]

use crate::common;

use cjin_ting::{NotReady, TestFile, Ting, TingError};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn a_left_out_checkpoint_past_the_end_starts_no_sync() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
case "$1" in
  status) echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":0,"modified":1,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}' ;;
  checkpoint)
    touch "$DIR/checkpoint-asked"
    sleep 3
    echo '{"pending":1,"fresh":false,"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"pending: src/a.rs"}]}}'
    exit 3 ;;
  sync) touch "$DIR/synced" ;;
  *) exit 9 ;;
esac
"#).with_question_bound(Duration::from_secs(3));
    let answer = ting.await_ready(Instant::now() + Duration::from_secs(1), &BTreeSet::from(["gen".into()]));
    common::settled(dir.path());
    assert_eq!(answer, Err(NotReady::Stale("pending changes: 0 added, 1 modified, 0 removed".into())));
    assert!(dir.path().join("checkpoint-asked").exists());
    assert!(!dir.path().join("synced").exists());
    let _ = ting.check_fresh(Instant::now() + Duration::from_secs(5), &BTreeSet::new());
    assert!(common::wait_for_file(&dir.path().join("synced")));
}

