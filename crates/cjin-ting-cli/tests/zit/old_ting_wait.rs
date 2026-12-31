// codechi:test zit
#![cfg(unix)]

use crate::common;

use cjin_ting::{NotReady, Ting};
use std::time::{Duration, Instant};

#[test]
fn old_ting_wait_answers_too_old() {
    let cases = [
        ("partial rebuilding", r#"{"initialized":true,"version":"1.0.0","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":true,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"partial"}}"#),
        ("unknown layer", r#"{"initialized":true,"version":"1.0.0","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"building"}}"#),
        ("queued layer", r#"{"initialized":true,"version":"1.0.0","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"queued","queuePlace":4}}"#),
    ];
    let mut failures = Vec::new();
    for (name, status) in cases {
        let dir = tempfile::tempdir().unwrap();
        let status = common::status_for_top(status, dir.path());
        let ting = common::scripted_ting(dir.path(), &format!(r#"
[ "$1" = status ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] && [ "$#" = 3 ] || exit 9
echo '{status}'
"#));
        let actual = ting.await_ready(Instant::now() + Duration::from_secs(5), &std::collections::BTreeSet::new());
        let expected = Err(NotReady::TooOld("1.0.0".into()));
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
