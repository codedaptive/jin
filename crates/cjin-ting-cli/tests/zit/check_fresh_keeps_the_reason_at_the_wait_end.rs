// codechi:test zit
#![cfg(unix)]

use crate::common;
use cjin_ting::{NotReady, Ting, TingError};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn check_fresh_keeps_stale_when_the_wait_ends() {
    let mut failures = Vec::new();
    for (name, checkpoint, status, after_checkpoint) in [
        ("silent checkpoint", "sleep 3", "cat \"$DIR/stale.json\"", false),
        ("fresh checkpoint then silent status", "echo '{\"pending\":0,\"fresh\":true}'", "if [ -f \"$DIR/calls\" ]; then echo status > \"$DIR/after_checkpoint\"; sleep 3; else cat \"$DIR/stale.json\"; fi", true),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let top = dir.path();
        let mut status: serde_json::Value = serde_json::from_str(&common::ready_status(top)).unwrap();
        status["index"]["reindexRecommended"] = serde_json::json!(true);
        std::fs::write(top.join("stale.json"), status.to_string()).unwrap();
        let script = format!(r#"
case "$1" in
  status) {status} ;;
  checkpoint) echo checkpoint >> "$DIR/calls"; {checkpoint} ;;
  *) exit 9 ;;
esac
"#);
        let ting = common::scripted_ting(top, &script).with_question_bound(Duration::from_secs(4));
        let answer = ting.check_fresh(Instant::now() + Duration::from_secs(1), &BTreeSet::new());
        common::settled(top);
        let calls = std::fs::read_to_string(top.join("calls")).unwrap_or_default();
        let expected = Err(TingError::NotReady(NotReady::Stale("reindex recommended".into())));
        let asked_after_checkpoint = top.join("after_checkpoint").is_file();
        if calls != "checkpoint\n" || asked_after_checkpoint != after_checkpoint || answer != expected {
            failures.push((name, calls, asked_after_checkpoint, answer, expected));
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
