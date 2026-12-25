// codechi:test zit
#![cfg(unix)]

use crate::common;

use cjin_ting::Ting;
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn check_fresh_does_not_sync_a_behind_checkpoint_after_its_index() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let mut reindex: serde_json::Value = serde_json::from_str(&common::ready_status(top)).unwrap();
    reindex["index"]["reindexRecommended"] = serde_json::json!(true);
    let mut pending: serde_json::Value = serde_json::from_str(&common::ready_status(top)).unwrap();
    pending["pendingChanges"]["added"] = serde_json::json!(1);
    std::fs::write(top.join("reindex.json"), reindex.to_string()).unwrap();
    std::fs::write(top.join("pending.json"), pending.to_string()).unwrap();
    std::fs::write(top.join("ready.json"), common::ready_status(top)).unwrap();
    let ting = common::scripted_ting(top, r#"
case "$1" in
  index) echo index >> "$DIR/index-calls"; touch "$DIR/indexed" ;;
  sync) echo sync >> "$DIR/sync-calls" ;;
  status)
    if [ ! -f "$DIR/indexed" ]; then cat "$DIR/reindex.json"
    elif [ ! -f "$DIR/behind-again" ]; then cat "$DIR/pending.json"
    else cat "$DIR/ready.json"; fi ;;
  checkpoint)
    if [ ! -f "$DIR/indexed" ] || [ -f "$DIR/behind-again" ]; then echo '{"pending":0,"fresh":true}'
    else
      if [ -f "$DIR/behind-after-index" ]; then touch "$DIR/behind-again"; else touch "$DIR/behind-after-index"; fi
      echo '{"pending":1,"fresh":false}'; exit 3
    fi ;;
  *) exit 9 ;;
esac
"#).with_catch_up(Duration::from_secs(10)).with_question_bound(Duration::from_secs(5));
    assert_eq!(ting.check_fresh(Instant::now() + Duration::from_secs(10), &BTreeSet::new()), Ok(()));
    common::settled(top);
    assert!(top.join("behind-after-index").exists());
    assert_eq!(std::fs::read_to_string(top.join("index-calls")).unwrap(), "index\n");
    assert!(!top.join("sync-calls").exists());
}
