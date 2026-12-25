// codechi:test zit
#![cfg(unix)]
#![allow(unused_imports)]

use crate::common;

use cjin_ting::{NotReady, TestFile, Ting, TingError, NOT_ASKED_PAST_DEADLINE};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn await_ready_with_a_past_deadline_starts_no_sync() {
    let mut failures = Vec::new();
    for within_past in [false, true] {
        let result = std::panic::catch_unwind(|| {
        let dir = tempfile::tempdir().unwrap();
        let past = Instant::now() - Duration::from_secs(1);
        let ting = common::scripted_ting(dir.path(), r#"
 case "$1" in
   status) sleep 1; echo '{"initialized":true,"projectPath":"'"$DIR"'","index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":1,"modified":0,"removed":0}}' ;;
   sync) touch "$DIR/synced" ;;
   *) exit 9 ;;
 esac
"#).with_deadline(within_past.then_some(past)).with_question_bound(Duration::from_secs(3));
        let answer = ting.await_ready(past, &BTreeSet::new());
        common::settled(dir.path());
        assert!(!dir.path().join("synced").exists(), "within_past={within_past}: sync started");
        assert_eq!(answer, Err(NotReady::Failed(NOT_ASKED_PAST_DEADLINE.into())), "within_past={within_past}");
        });
        if result.is_err() { failures.push(within_past); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
