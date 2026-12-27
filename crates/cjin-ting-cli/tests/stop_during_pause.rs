// codechi:test zit
#![cfg(unix)]

mod common;

use cjin_ting::{NotReady, StopKind, Ting};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn stop_during_the_pause_ends_the_wait_as_told() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let mut status: serde_json::Value = serde_json::from_str(&common::ready_status(top)).unwrap();
    status["layerBuild"]["state"] = serde_json::json!("running");
    std::fs::write(top.join("building.json"), status.to_string()).unwrap();
    let ting = common::scripted_ting(top, r#"
case "$1" in
  status)
    cat "$DIR/building.json"
    echo status >> "$DIR/status-calls"
    echo $$ > "$DIR/status.tmp"
    mv "$DIR/status.tmp" "$DIR/status-call" ;;
  *) exit 9 ;;
esac
"#);
    let status_call = top.join("status-call");
    let stopper = std::thread::spawn(move || {
        assert!(common::wait_for_file(&status_call));
        let pid = std::fs::read_to_string(status_call).unwrap();
        assert!(common::gone(pid.trim()));
        std::thread::sleep(Duration::from_millis(50));
        cjin_runner::request_stop();
    });
    let answer = ting.await_ready(Instant::now() + Duration::from_secs(10), &BTreeSet::new());
    stopper.join().unwrap();
    assert_eq!(answer, Err(NotReady::Stopped(StopKind::Told, common::WAIT_TOLD.into(), None)));
}
