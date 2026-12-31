// codechi:test zit
#![cfg(unix)]
#![allow(unused_imports)]

use crate::common;

use cjin_ting::{NotReady, StopKind, Ting, TingError};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn a_listing_stops_at_within() {
    let dir = tempfile::tempdir().unwrap();
    let until = Instant::now() + Duration::from_secs(2);
    let ting = common::scripted_ting(dir.path(), r#"
 echo $$ >> "$DIR/pids"
 case "$1" in
   --version) echo '1.1.6 (abc)' ;;
   tests)
     echo tests >> "$DIR/asked"
     echo '{"tests":[],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"indexing files"}]}}' ;;
   status)
     echo status >> "$DIR/status-asked"
     echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":true,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}' ;;
   *) exit 9 ;;
 esac
"#).with_deadline(Some(until));
    let answer = ting.test_files(&BTreeSet::new());
    let pids = std::fs::read_to_string(dir.path().join("pids")).unwrap();
    let holders: Vec<_> = pids.lines().filter(|pid| common::alive(pid)).map(|pid| common::Holder(pid.to_owned())).collect();
    assert!(std::fs::read_to_string(dir.path().join("asked")).unwrap().lines().count() >= 1);
    assert!(std::fs::read_to_string(dir.path().join("status-asked")).unwrap().lines().count() >= 1);
    assert_eq!(answer, Err(TingError::NotReady(NotReady::Stopped(StopKind::Bound, common::BOUND.into(), None))));
    assert!(holders.is_empty(), "a stand-in process is still running");
}

