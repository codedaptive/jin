// codechi:test zit
#![cfg(unix)]

mod common;

use cjin_ting::{NotReady, NotYetWhy, Ting, TingError};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn test_files_keeps_its_answer_when_bound_falls_after_listing_end() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
case "$1" in
  --version) echo '1.1.6 (abc)' ;;
  tests) echo '{"tests":[],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"indexing files"}]}}' ;;
  status) exec sleep 300 ;;
  *) exit 9 ;;
esac
"#).with_question_bound(Duration::from_secs(1));
    let start = Instant::now();
    let ting = ting.with_deadline(Some(start + Duration::from_secs(1) + Duration::from_millis(120)));

    assert_eq!(
        ting.test_files(&BTreeSet::new()),
        Err(TingError::NotReady(NotReady::NotYet(NotYetWhy::Building)))
    );
}
