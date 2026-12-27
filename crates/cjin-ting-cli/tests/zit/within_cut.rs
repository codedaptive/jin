// codechi:test zit
#![cfg(unix)]

use crate::common;

use cjin_ting::{NotReady, NotYetWhy, StopKind, Ting, TingError};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

fn count(top: &Path, name: &str) -> usize {
    fs::read_to_string(top.join(name)).unwrap_or_default().lines().count()
}

#[test]
fn a_within_cut_of_await_ready_is_stopped_at_bound() {
    let mut failed = Vec::new();
    for row in ["within", "past", "until"] {
        if std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let top = dir.path();
            let mut building: Value = serde_json::from_str(&common::ready_status(top)).unwrap();
            building["layerBuild"]["state"] = json!("running");
            fs::write(top.join("building"), building.to_string()).unwrap();
            let ting = common::scripted_ting(top, r#"
case "$1" in
  status) echo status >> "$DIR/status-calls"; cat "$DIR/building" ;;
  *) echo "$1" >> "$DIR/other-calls"; exit 9 ;;
esac
"#);
            let start = Instant::now();
            let deadline = match row {
                "within" => Some(start + Duration::from_secs(2)),
                "past" => Some(start - Duration::from_secs(1)),
                _ => None,
            };
            let until = start + Duration::from_secs(if row == "until" { 1 } else { 10 });
            let answer = ting.with_deadline(deadline).await_ready(until, &BTreeSet::new());
            let expected = if row == "until" {
                Err(NotReady::NotYet(NotYetWhy::Building))
            } else {
                Err(NotReady::Stopped(StopKind::Bound, common::BOUND.into(),
                    if row == "within" { Some("layerBuild.state running".into()) } else { None }))
            };
            assert_eq!(answer, expected, "{row}");
            if row == "past" { assert_eq!(count(top, "status-calls"), 0, "{row}"); }
            else { assert!(count(top, "status-calls") >= 1, "{row}"); }
            assert_eq!(count(top, "other-calls"), 0, "{row}");
        }).is_err() { failed.push(row); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn a_within_cut_of_check_fresh_is_stopped_at_bound() {
    let mut failures = Vec::new();
    for row in ["within", "past"] {
        if std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let top = dir.path();
            fs::write(top.join("ready.json"), common::ready_status(top)).unwrap();
            let ting = common::scripted_ting(top, r#"
case "$1" in
  status) cat "$DIR/ready.json" ;;
  checkpoint) echo checkpoint >> "$DIR/checkpoint-calls"; printf '{"indexBuild":"building","root":"%s"}\n' "$DIR" ;;
  *) echo "$1" >> "$DIR/other-calls"; exit 9 ;;
esac
"#);
            let start = Instant::now();
            let deadline = if row == "past" { start - Duration::from_secs(1) } else { start + Duration::from_secs(2) };
            let answer = ting.with_deadline(Some(deadline)).check_fresh(start + Duration::from_secs(10), &BTreeSet::new());
            assert_eq!(answer, Err(TingError::NotReady(NotReady::Stopped(StopKind::Bound, common::BOUND.into(), None))), "{row}");
            if row == "past" { assert_eq!(count(top, "checkpoint-calls"), 0, "{row}"); }
            else { assert!(count(top, "checkpoint-calls") >= 1, "{row}"); }
            assert_eq!(count(top, "other-calls"), 0, "{row}");
        }).is_err() { failures.push(row); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn a_within_cut_of_test_files_is_stopped_at_bound() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = common::scripted_ting(top, r#"
case "$1" in
  --version) echo version >> "$DIR/version-calls"; echo '1.1.6 (abc)' ;;
  tests) echo "$1" >> "$DIR/question-calls"; exec sleep 30 ;;
  *) echo "$1" >> "$DIR/other-calls"; exit 9 ;;
esac
"#).with_deadline(Some(Instant::now() + Duration::from_secs(2)));
    let answer = ting.test_files(&BTreeSet::new());
    common::settled(top);
    assert_eq!(answer, Err(TingError::NotReady(NotReady::Stopped(StopKind::Bound, common::BOUND.into(), None))));
    assert_eq!(count(top, "question-calls"), 1);
    assert_eq!(count(top, "version-calls"), 1);
    assert_eq!(count(top, "other-calls"), 0);
}
