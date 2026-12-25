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
fn a_second_check_fresh_after_catching_up_does_not_sync_again() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
if [ "$1" = sync ]; then
    echo sync >> "$DIR/sync-calls"
    touch "$DIR/synced"
    exit 0
fi
if [ "$1" = status ]; then echo 'READY_STATUS'; exit 0; fi
[ "$1 $2" = "checkpoint --json" ] || exit 9
if [ -f "$DIR/synced" ] && [ ! -f "$DIR/stale-again" ]; then
    echo '{"pending":0,"fresh":true}'
else
    echo '{"pending":1,"fresh":false}'
    exit 3
fi
"#.replace("READY_STATUS", &common::ready_status(dir.path())).as_str()).with_catch_up(Duration::from_secs(20)).with_question_bound(Duration::from_secs(5));
    let started = Instant::now();
    let first = ting.check_fresh(started + Duration::from_secs(10), &BTreeSet::new());
    assert_eq!(first, Ok(()));
    assert!(common::wait_for_file(&dir.path().join("synced")));
    std::fs::write(dir.path().join("stale-again"), "").unwrap();
    let until = Instant::now() + Duration::from_secs(1);
    let second = ting.check_fresh(until, &BTreeSet::new());
    match second {
        Err(TingError::Other(text)) => assert_stale_text(&text, 1),
        answer => panic!("unexpected answer: {answer:?}"),
    }
    common::settled(dir.path());
    assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap(), "sync\n");
}

