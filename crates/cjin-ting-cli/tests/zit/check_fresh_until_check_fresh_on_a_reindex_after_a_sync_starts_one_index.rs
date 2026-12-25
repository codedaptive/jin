// codechi:test zit
#![cfg(unix)]

use crate::common;

use cjin_ting::Ting;
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn check_fresh_on_a_reindex_after_a_sync_starts_one_index() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("synced"), "").unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
case "$1" in
  sync) echo sync >> "$DIR/sync-calls" ;;
  index) echo index >> "$DIR/index-calls"; touch "$DIR/indexed" ;;
  checkpoint) echo '{"pending":0,"fresh":true}' ;;
  status)
    echo status >> "$DIR/status-calls"
    recommended=false
    if [ -f "$DIR/synced" ] && [ ! -f "$DIR/indexed" ]; then recommended=true; fi
    echo "{\"initialized\":true,\"projectPath\":\"$DIR\",\"version\":\"1.1.6\",\"pendingChanges\":{\"added\":0,\"modified\":0,\"removed\":0},\"rebuildInProgress\":false,\"index\":{\"state\":\"complete\",\"reindexRecommended\":$recommended,\"filesNeedingReindex\":0}}" ;;
  *) exit 9 ;;
esac
"#).with_catch_up(Duration::from_secs(5)).with_question_bound(Duration::from_secs(3));
    assert_eq!(ting.check_fresh(Instant::now() + Duration::from_secs(10), &BTreeSet::new()), Ok(()));
    assert!(std::fs::read_to_string(dir.path().join("status-calls")).unwrap().lines().count() >= 2);
    assert!(!dir.path().join("sync-calls").exists());
    assert_eq!(std::fs::read_to_string(dir.path().join("index-calls")).unwrap(), "index\n");
}
