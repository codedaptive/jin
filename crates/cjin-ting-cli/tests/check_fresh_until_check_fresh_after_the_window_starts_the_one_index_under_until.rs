#![cfg(unix)]
#![allow(unused_imports)]

mod common;

use cjin_ting::{NotReady, TestFile, Ting, TingError};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn check_fresh_after_the_window_starts_the_one_index_under_until() {
    let mut failures = Vec::new();
    for name in ["clears", "persistent"] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            if name == "persistent" { std::fs::write(dir.path().join("persistent"), "").unwrap(); }
            let ting = common::scripted_ting(dir.path(), r#"
case "$1" in
  sync) echo sync >> "$DIR/sync-calls"; touch "$DIR/synced" ;;
  index) echo index >> "$DIR/index-calls"; touch "$DIR/indexed" ;;
  checkpoint)
    if [ -f "$DIR/synced" ]; then echo '{"pending":0,"fresh":true}';
    else echo '{"pending":1,"fresh":false}'; exit 3; fi ;;
  status)
    recommended=false
    if [ -f "$DIR/recommend" ] && { [ ! -f "$DIR/indexed" ] || [ -f "$DIR/persistent" ]; }; then recommended=true; fi
    echo "{\"initialized\":true,\"projectPath\":\"$DIR\",\"version\":\"1.1.6\",\"pendingChanges\":{\"added\":0,\"modified\":0,\"removed\":0},\"rebuildInProgress\":false,\"index\":{\"state\":\"complete\",\"reindexRecommended\":$recommended,\"filesNeedingReindex\":0}}" ;;
  *) exit 9 ;;
esac
"#).with_catch_up(Duration::from_secs(1)).with_question_bound(Duration::from_secs(3));
            let began = Instant::now();
            assert_eq!(ting.check_fresh(began + Duration::from_secs(10), &BTreeSet::new()), Ok(()), "{name}");
            assert!(!dir.path().join("index-calls").exists(), "{name}");
            std::thread::sleep((began + Duration::from_millis(1500)).saturating_duration_since(Instant::now()));
            std::fs::write(dir.path().join("recommend"), "").unwrap();
            let until = Instant::now() + Duration::from_secs(5);
            let answer = ting.check_fresh(until, &BTreeSet::new());
            let stale = Err(TingError::NotReady(NotReady::Stale("reindex recommended".into())));
            if name == "persistent" {
                assert_eq!(answer, stale, "{name}");
                assert!(Instant::now() >= until - Duration::from_millis(250), "{name}");
                assert!(Instant::now() < until + Duration::from_secs(3), "{name}");
            } else {
                assert_eq!(answer, Ok(()), "{name}");
                assert!(Instant::now() < until - Duration::from_secs(1), "{name}");
            }
            assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap(), "sync\n", "{name}");
            assert_eq!(std::fs::read_to_string(dir.path().join("index-calls")).unwrap(), "index\n", "{name}");
        });
        if result.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

