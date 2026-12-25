// codechi:test zit
#![cfg(unix)]

use crate::common;
use cjin_ting::Ting;
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn a_later_check_fresh_catches_up_after_the_first() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), &r#"
case "$1" in
  sync) echo sync >> "$DIR/sync-calls"; touch "$DIR/synced" ;;
  checkpoint)
    if [ ! -f "$DIR/first-checkpoint" ]; then
      touch "$DIR/first-checkpoint"
      echo '{"pending":0,"fresh":true}'
    elif [ -f "$DIR/synced" ]; then
      echo '{"pending":0,"fresh":true}'
    else
      echo '{"pending":1,"fresh":false}'; exit 3
    fi ;;
  status) echo 'READY_STATUS' ;;
  *) exit 9 ;;
esac
"#.replace("READY_STATUS", &common::ready_status(dir.path())))
        .with_catch_up(Duration::ZERO);
    assert_eq!(ting.check_fresh(Instant::now() + Duration::from_secs(20), &BTreeSet::new()), Ok(()));
    assert!(!dir.path().join("sync-calls").exists());
    assert_eq!(ting.check_fresh(Instant::now() + Duration::from_secs(10), &BTreeSet::new()), Ok(()));
    common::settled(dir.path());
    assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap(), "sync\n");
}
