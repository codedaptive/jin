// codechi:test zit
#![cfg(unix)]

use crate::common;
use cjin_ting::{NotReady, Ting, TingError};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn a_later_listing_catches_up_only_inside_the_one_wait() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), &r#"
case "$1" in
  --version) echo '1.1.6 (abc)' ;;
  checkpoint)
    echo checkpoint >> "$DIR/checkpoint-calls"
    if [ -f "$DIR/after-wait" ]; then echo checkpoint >> "$DIR/late-checkpoint-calls"; fi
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
    assert_eq!(ting.check_fresh(until, &BTreeSet::new()), Ok(()));
    assert!(!dir.path().join("sync-calls").exists());
    std::fs::write(dir.path().join("behind"), "").unwrap();
    let marker = dir.path().join("after-wait");
    let mark_after_wait = std::thread::spawn(move || {
        std::thread::sleep((until + cjin_ting_cli::PAUSE / 2).saturating_duration_since(Instant::now()));
        std::fs::write(marker, "").unwrap();
    });
    let answer = ting.test_files(&BTreeSet::new());
    mark_after_wait.join().unwrap();
    common::settled(dir.path());
    let calls = std::fs::read_to_string(dir.path().join("checkpoint-calls")).unwrap();
    assert!(calls.lines().count() >= 2, "listing did not ask a checkpoint: {calls:?}");
    assert!(!dir.path().join("late-checkpoint-calls").exists(), "checkpoint asked after the one wait");
    assert!(matches!(answer, Err(TingError::NotReady(NotReady::Stale(_)))), "unexpected answer: {answer:?}");
    assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap(), "sync\n");
}

macro_rules! later_listing_after_wait {
    ($( $name:ident: ($from:literal, $to:literal, $reason:literal) ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let dir = tempfile::tempdir().unwrap();
                let ting = common::scripted_ting(dir.path(), &r#"
case "$1" in
  --version) echo '1.1.6 (abc)' ;;
  checkpoint) echo '{"pending":0,"fresh":true}' ;;
  index) echo index >> "$DIR/index-calls" ;;
  sync) echo sync >> "$DIR/sync-calls" ;;
  tests) echo '{"tests":[],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"indexing files"}]}}' ;;
  status)
    if [ -f "$DIR/stale" ]; then echo 'STALE_STATUS'; else echo 'READY_STATUS'; fi ;;
  *) exit 9 ;;
esac
"#.replace("STALE_STATUS", &common::ready_status(dir.path()).replace($from, $to))
    .replace("READY_STATUS", &common::ready_status(dir.path())))
                    .with_question_bound(Duration::from_secs(4));
                let until = Instant::now() + Duration::from_secs(1);
                assert_eq!(ting.check_fresh(until, &BTreeSet::new()), Ok(()));
                std::thread::sleep((until + Duration::from_millis(10)).saturating_duration_since(Instant::now()));
                std::fs::write(dir.path().join("stale"), "").unwrap();
                let answer = ting.test_files(&BTreeSet::new());
                common::settled(dir.path());
                assert!(!dir.path().join("index-calls").exists(), "listing started an index after the one wait");
                assert!(!dir.path().join("sync-calls").exists(), "listing started a sync after the one wait");
                assert_eq!(answer, Err(TingError::NotReady(NotReady::Stale($reason.into()))));
            }
        )+
    };
}

later_listing_after_wait! {
    a_later_listing_starts_no_index_after_the_one_wait: (
        "\"reindexRecommended\":false", "\"reindexRecommended\":true", "reindex recommended"
    ),
    a_later_listing_starts_no_sync_after_the_one_wait: (
        "\"pendingChanges\":{\"added\":0,\"modified\":0,\"removed\":0}",
        "\"pendingChanges\":{\"added\":1,\"modified\":2,\"removed\":3}",
        "pending changes: 1 added, 2 modified, 3 removed"
    ),
}
