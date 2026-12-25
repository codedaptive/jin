// codechi:test zit
#![cfg(unix)]

use crate::common;
use cjin_ting::{NotReady, Ting, TingError};
use std::collections::BTreeSet;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[test]
fn a_later_listing_catches_up_only_inside_the_one_wait() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), &r#"
case "$1" in
  --version) echo '1.1.6 (abc)' ;;
  checkpoint)
    perl -MTime::HiRes=time -e 'printf "%d\n", time*1000' >> "$DIR/checkpoint-stamps"
    if [ -f "$DIR/behind" ]; then echo '{"pending":1,"fresh":false}'; exit 3; fi
    echo '{"pending":0,"fresh":true}' ;;
  sync) echo sync >> "$DIR/sync-calls" ;;
  tests) echo '{"tests":[],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"indexing files"}]}}' ;;
  status)
    if [ -f "$DIR/behind" ]; then
      echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":1,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}'
    else
      echo 'READY_STATUS'
    fi ;;
  *) exit 9 ;;
esac
"#.replace("READY_STATUS", &common::ready_status(dir.path())))
        .with_question_bound(Duration::from_secs(4));
    let until = Instant::now() + Duration::from_secs(1);
    let bound = (SystemTime::now().duration_since(UNIX_EPOCH).unwrap() + Duration::from_secs(1)).as_millis();
    assert_eq!(ting.check_fresh(until, &BTreeSet::new()), Ok(()));
    assert!(!dir.path().join("sync-calls").exists());
    std::fs::write(dir.path().join("behind"), "").unwrap();
    let answer = ting.test_files(&BTreeSet::new());
    common::settled(dir.path());
    let stamps = std::fs::read_to_string(dir.path().join("checkpoint-stamps")).unwrap();
    assert!(stamps.lines().count() >= 2, "listing did not ask a checkpoint: {stamps:?}");
    assert!(stamps.lines().all(|stamp| stamp.parse::<u128>().unwrap() <= bound + cjin_ting_cli::PAUSE.as_millis()), "checkpoint asked after the one wait: {stamps:?}, bound {bound}");
    assert!(matches!(answer, Err(TingError::NotReady(NotReady::Stale(_)))), "unexpected answer: {answer:?}");
    assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap(), "sync\n");
}
