// codechi:test zit
#![cfg(unix)]
#![allow(unused_imports)]

use crate::common;

use cjin_ting::{NotReady, TestFile, Ting, TingError};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

fn assert_stale_text(text: &str, max_seconds: u64) {
    let seconds = text.strip_prefix("stale: 1 file pending in Ting's index; still behind after asking Ting to catch up (ccting sync) for up to ")
        .and_then(|rest| rest.strip_suffix(" s"))
        .and_then(|number| number.parse::<u64>().ok())
        .unwrap_or_else(|| panic!("unexpected stale text: {text}"));
    assert!((1..=max_seconds).contains(&seconds), "stale duration {seconds} exceeds {max_seconds}");
}


#[test]
fn a_stale_test_listing_after_catching_up_does_not_sync_again() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
case "$1" in
  --version) echo '1.1.6 (abc)' ;;
  sync) echo sync >> "$DIR/sync-calls"; touch "$DIR/synced" ;;
  checkpoint)
    if [ -f "$DIR/stale-again" ]; then
        touch "$DIR/later-checkpoint"
        echo '{"pending":1,"fresh":false}'; exit 3
    elif [ -f "$DIR/synced" ]; then
        echo '{"pending":0,"fresh":true}'
    else
        echo '{"pending":1,"fresh":false}'; exit 3
    fi ;;
  tests) echo '{"tests":[],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"indexing files"}]}}' ;;
  status)
    if [ -f "$DIR/stale-again" ]; then
        echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":1,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}'
    else
        echo 'READY_STATUS'
    fi ;;
  *) exit 9 ;;
esac
"#.replace("READY_STATUS", &common::ready_status(dir.path())).as_str()).with_catch_up(Duration::from_secs(20)).with_question_bound(Duration::from_secs(3));
    let started = Instant::now();
    assert_eq!(ting.check_fresh(started + Duration::from_secs(10), &BTreeSet::new()), Ok(()));
    assert!(common::wait_for_file(&dir.path().join("synced")));
    std::fs::write(dir.path().join("stale-again"), "").unwrap();
    let asked = Instant::now();
    let listing_end = asked + Duration::from_secs(3);
    let answer = ting.test_files(&BTreeSet::new());
    match answer {
        Err(TingError::NotReady(NotReady::Stale(text))) => {
            assert_stale_text(&text, listing_end.duration_since(asked).as_secs());
        }
        answer => panic!("unexpected answer: {answer:?}"),
    }
    assert!(dir.path().join("later-checkpoint").exists(), "listing did not attempt catch-up");
    common::settled(dir.path());
    assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap(), "sync\n");
}

