// codechi:test zit
#![cfg(unix)]

mod common;

use cjin_ting::{NotReady, StopKind, Ting};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn stop_during_left_out_checkpoint_is_returned() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let mut status: serde_json::Value = serde_json::from_str(&common::ready_status(top)).unwrap();
    status["pendingChanges"]["modified"] = serde_json::json!(1);
    std::fs::write(top.join("stale.json"), status.to_string()).unwrap();
    let ting = common::scripted_ting(top, r#"
case "$1" in
  status) cat "$DIR/stale.json" ;;
  checkpoint)
    echo $$ > "$DIR/checkpoint.tmp"
    mv "$DIR/checkpoint.tmp" "$DIR/checkpoint-pid"
    exec sleep 300 ;;
  *) exit 9 ;;
esac
"#);
    let pid = top.join("checkpoint-pid");
    let stopper = std::thread::spawn(move || {
        assert!(common::wait_for_file(&pid));
        cjin_runner::request_stop();
    });
    let left_out = BTreeSet::from(["gen".to_owned()]);
    let answer = ting.await_ready(Instant::now() + Duration::from_secs(10), &left_out);
    stopper.join().unwrap();
    match answer {
        Err(NotReady::Stopped(StopKind::Told, text, _)) => {
            assert!(
                text.contains(&format!("ccting checkpoint --json {}", top.display())) && !text.contains("ccting sync"),
                "{text}"
            );
        }
        other => panic!("expected a told stop for checkpoint, got {other:?}"),
    }
}
