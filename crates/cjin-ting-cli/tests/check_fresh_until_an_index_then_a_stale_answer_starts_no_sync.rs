#![cfg(unix)]
#![allow(unused_imports)]

mod common;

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
fn an_index_then_a_stale_answer_starts_no_sync() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
case "$1" in
  --version) echo '1.1.6 (abc)' ;;
  index) echo index >> "$DIR/index-calls"; touch "$DIR/indexed" ;;
  sync) echo sync >> "$DIR/sync-calls" ;;
  status)
    if [ -f "$DIR/indexed" ]; then added=1; recommended=false; else added=0; recommended=true; fi
    echo "{\"initialized\":true,\"projectPath\":\"$DIR\",\"version\":\"1.1.6\",\"pendingChanges\":{\"added\":$added,\"modified\":0,\"removed\":0},\"rebuildInProgress\":false,\"index\":{\"state\":\"complete\",\"reindexRecommended\":$recommended,\"filesNeedingReindex\":0},\"layerBuild\":{\"state\":\"built\"}}" ;;
  checkpoint)
    if [ -f "$DIR/listing-started" ]; then touch "$DIR/listing-checkpoint"; fi
    echo '{"pending":1,"fresh":false}'; exit 3 ;;
  tests) echo '{"tests":[],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"indexing files"}]}}' ;;
  *) exit 9 ;;
esac
"#).with_catch_up(Duration::from_secs(20)).with_question_bound(Duration::from_secs(3));
    let first = ting.await_ready(Instant::now() + Duration::from_secs(3), &BTreeSet::new());
    assert_eq!(first, Err(NotReady::Stale("pending changes: 1 added, 0 modified, 0 removed".into())));
    assert_eq!(std::fs::read_to_string(dir.path().join("index-calls")).unwrap(), "index\n");
    let until = Instant::now() + Duration::from_secs(3);
    assert_eq!(ting.await_ready(until, &BTreeSet::new()), Err(NotReady::Stale(
        "pending changes: 1 added, 0 modified, 0 removed".into(),
    )));
    assert!(Instant::now() >= until);
    let until = Instant::now() + Duration::from_secs(3);
    match ting.check_fresh(until, &BTreeSet::new()) {
        Err(TingError::Other(text)) => assert_stale_text(&text, 3),
        answer => panic!("unexpected answer: {answer:?}"),
    }
    std::fs::write(dir.path().join("listing-started"), "").unwrap();
    match ting.test_files(&BTreeSet::new()) {
        Err(TingError::NotReady(NotReady::Stale(text))) => assert_stale_text(&text, 3),
        answer => panic!("unexpected answer: {answer:?}"),
    }
    assert!(dir.path().join("listing-checkpoint").exists());
    common::settled(dir.path());
    assert_eq!(std::fs::read_to_string(dir.path().join("index-calls")).unwrap(), "index\n");
    assert!(!dir.path().join("sync-calls").exists());
}

