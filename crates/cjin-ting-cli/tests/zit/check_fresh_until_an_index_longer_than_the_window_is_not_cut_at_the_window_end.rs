// codechi:test zit
#![cfg(unix)]
#![allow(unused_imports)]

use crate::common;

use cjin_ting::{NotReady, TestFile, Ting, TingError};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn an_index_longer_than_the_window_is_not_cut_at_the_window_end() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
case "$1" in
  sync) echo sync >> "$DIR/sync-calls"; touch "$DIR/synced" ;;
  index)
    echo index >> "$DIR/index-calls"
    echo $$ > "$DIR/indexpid-writing"
    mv "$DIR/indexpid-writing" "$DIR/indexpid"
    sleep 3
    touch "$DIR/index-done" ;;
  checkpoint)
    if [ -f "$DIR/synced" ]; then echo '{"pending":0,"fresh":true}';
    else echo '{"pending":1,"fresh":false}'; exit 3; fi ;;
  status)
    if [ -f "$DIR/synced" ] && [ ! -f "$DIR/indexpid" ]; then recommended=true; else recommended=false; fi
    echo "{\"initialized\":true,\"projectPath\":\"$DIR\",\"version\":\"1.1.6\",\"pendingChanges\":{\"added\":0,\"modified\":0,\"removed\":0},\"rebuildInProgress\":false,\"index\":{\"state\":\"complete\",\"reindexRecommended\":$recommended,\"filesNeedingReindex\":0}}" ;;
  *) exit 9 ;;
esac
"#).with_catch_up(Duration::from_secs(1)).with_question_bound(Duration::from_secs(3));
    let began = Instant::now();
    assert_eq!(ting.check_fresh(began + Duration::from_secs(8), &BTreeSet::new()), Ok(()));
    assert!(began.elapsed() < Duration::from_secs(1));
    let pid = std::fs::read_to_string(dir.path().join("indexpid")).unwrap();
    std::thread::sleep((began + Duration::from_millis(1500)).saturating_duration_since(Instant::now()));
    assert!(common::alive(pid.trim()));
    while !dir.path().join("index-done").exists() && began.elapsed() < Duration::from_secs(6) {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(dir.path().join("index-done").exists());
    assert!(began.elapsed() >= Duration::from_secs(3));
    assert!(began.elapsed() < Duration::from_secs(6));
    assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap(), "sync\n");
    assert_eq!(std::fs::read_to_string(dir.path().join("index-calls")).unwrap(), "index\n");
}

