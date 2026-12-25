#![cfg(unix)]
#![allow(unused_imports)]

mod common;

use cjin_ting::{NotReady, TestFile, Ting, TingError};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn check_fresh_on_a_reindex_after_a_sync_starts_one_index() {
    let mut failures = Vec::new();
    for name in ["clears", "persistent", "fresh"] {
        let result = std::panic::catch_unwind(|| {
        let dir = tempfile::tempdir().unwrap();
        if name == "persistent" { std::fs::write(dir.path().join("persistent"), "").unwrap(); }
        if name == "fresh" { std::fs::write(dir.path().join("synced"), "").unwrap(); }
        let ting = common::scripted_ting(dir.path(), r#"
case "$1" in
  sync) echo sync >> "$DIR/sync-calls"; touch "$DIR/synced" ;;
  index) echo index >> "$DIR/index-calls"; touch "$DIR/indexed" ;;
  checkpoint)
    if [ -f "$DIR/synced" ]; then echo '{"pending":0,"fresh":true}';
    else echo '{"pending":1,"fresh":false}'; exit 3; fi ;;
  status)
    echo status >> "$DIR/status-calls"
    recommended=false
    if [ -f "$DIR/synced" ] && { [ ! -f "$DIR/indexed" ] || [ -f "$DIR/persistent" ]; }; then recommended=true; fi
    echo "{\"initialized\":true,\"projectPath\":\"$DIR\",\"version\":\"1.1.6\",\"pendingChanges\":{\"added\":0,\"modified\":0,\"removed\":0},\"rebuildInProgress\":false,\"index\":{\"state\":\"complete\",\"reindexRecommended\":$recommended,\"filesNeedingReindex\":0}}" ;;
  *) exit 9 ;;
esac
"#).with_catch_up(Duration::from_secs(5)).with_question_bound(Duration::from_secs(3));
        let began = Instant::now();
        let answer = ting.check_fresh(began + Duration::from_secs(10), &BTreeSet::new());
        let stale = Err(TingError::NotReady(NotReady::Stale("reindex recommended".into())));
        if name == "persistent" {
            assert_eq!(answer, stale, "{name}");
            assert!(Instant::now() >= began + Duration::from_secs(10) - Duration::from_millis(250), "{name}");
            assert!(Instant::now() < began + Duration::from_secs(13), "{name}");
            assert!(dir.path().join("index-calls").exists(), "{name}");
        } else {
            assert_eq!(answer, Ok(()), "{name}");
        }
        if name == "fresh" {
            assert!(std::fs::read_to_string(dir.path().join("status-calls")).unwrap_or_default().lines().count() >= 2, "{name}");
            assert!(!dir.path().join("sync-calls").exists(), "{name}");
            assert_eq!(std::fs::read_to_string(dir.path().join("index-calls")).unwrap(), "index\n", "{name}");
        } else {
            assert!(dir.path().join("index-calls").exists(), "{name}");
            assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap(), "sync\n", "{name}");
            assert_eq!(std::fs::read_to_string(dir.path().join("index-calls")).unwrap(), "index\n", "{name}");
        }
        });
        if result.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

