// codechi:test zit
#![cfg(unix)]

use crate::common;
use cjin_ting::{NotReady, Ting, TingError};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn check_fresh_asks_again_after_reindex_silence() {
    let mut failures = Vec::new();
    for (name, always_silent, expected) in [
        ("silent once then ready", false, Ok(())),
        ("silent throughout", true, Err(TingError::NotReady(NotReady::Stale("reindex recommended".into())))),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let top = dir.path();
        let mut reindex: serde_json::Value = serde_json::from_str(&common::ready_status(top)).unwrap();
        reindex["index"]["reindexRecommended"] = serde_json::json!(true);
        std::fs::write(top.join("reindex.json"), reindex.to_string()).unwrap();
        std::fs::write(top.join("ready.json"), common::ready_status(top)).unwrap();
        if always_silent {
            std::fs::write(top.join("always-silent"), "").unwrap();
        }
        let ting = common::scripted_ting(top, r#"
case "$1" in
  checkpoint) echo '{"pending":0,"fresh":true}' ;;
  index) touch "$DIR/indexed" ;;
  status)
    if [ ! -f "$DIR/indexed" ]; then cat "$DIR/reindex.json"
    else
      echo status >> "$DIR/status-after-index"
      if [ -f "$DIR/always-silent" ] || [ ! -f "$DIR/silent-once" ]; then
        touch "$DIR/silent-once"
        sleep 1
      else cat "$DIR/ready.json"; fi
    fi ;;
  *) exit 9 ;;
esac
"#).with_ready_bound(Duration::from_millis(150)).with_question_bound(Duration::from_secs(4));
        let answer = ting.check_fresh(Instant::now() + Duration::from_secs(3), &BTreeSet::new());
        common::settled(top);
        let calls = std::fs::read_to_string(top.join("status-after-index")).unwrap();
        if calls.lines().count() <= 1 || answer != expected {
            failures.push((name, calls, answer, expected));
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn check_fresh_keeps_the_newest_silence_without_an_earlier_reason() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    std::fs::write(top.join("ready.json"), common::ready_status(top)).unwrap();
    let ting = common::scripted_ting(top, r#"
case "$1" in
  checkpoint) echo '{"pending":0,"fresh":true}' ;;
  status)
    if [ ! -f "$DIR/first-status" ]; then
      touch "$DIR/first-status"
      cat "$DIR/ready.json"
    else
      echo status >> "$DIR/silent-statuses"
      sleep 5
    fi ;;
  *) exit 9 ;;
esac
"#).with_ready_bound(Duration::from_millis(1100)).with_question_bound(Duration::from_secs(4));
    let answer = ting.check_fresh(Instant::now() + Duration::from_millis(1900), &BTreeSet::new());
    common::settled(top);
    let calls = std::fs::read_to_string(top.join("silent-statuses")).unwrap_or_default();
    assert_eq!(calls.lines().count(), 2);
    assert_eq!(answer, Err(TingError::NotReady(NotReady::Silent(1))));
}
