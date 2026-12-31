// codechi:test zit
#![cfg(unix)]

mod common;

use cjin_ting::{StopKind, Ting, TingError};
use std::collections::BTreeSet;

#[test]
fn stop_during_in_flight_status_is_returned() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = common::scripted_ting(top, r#"
case "$1" in
  --version) echo '1.1.6 (abc)' ;;
  tests) echo '{"tests":[],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"indexing files"}]}}' ;;
  status)
    echo $$ > "$DIR/status.tmp"
    mv "$DIR/status.tmp" "$DIR/status-pid"
    exec sleep 300 ;;
  *) exit 9 ;;
esac
"#);
    let pid = top.join("status-pid");
    let stopper = std::thread::spawn(move || {
        assert!(common::wait_for_file(&pid));
        cjin_runner::request_stop();
    });
    let answer = ting.test_files(&BTreeSet::new());
    stopper.join().unwrap();
    match answer {
        Err(TingError::Stopped(StopKind::Told, text)) => {
            assert!(text.contains(&format!("ccting status --json {}", top.display())), "{text}");
        }
        other => panic!("expected a told stop for status, got {other:?}"),
    }
}
