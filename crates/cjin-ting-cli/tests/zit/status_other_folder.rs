// codechi:test zit
#![cfg(unix)]

use crate::common;

use cjin_ting::{NotReady, Ting};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::fs;
use std::time::{Duration, Instant};

#[test]
fn check_fresh_checks_the_build_note_root() {
    let mut failures = Vec::new();
    for row in ["other", "own", "missing"] {
        if std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let top = dir.path().join("inner");
            fs::create_dir(&top).unwrap();
            let (note, expected) = match row {
                "other" => (json!({"indexBuild":"building", "root":dir.path()}), Err(cjin_ting::TingError::NoIndex(top.clone()))),
                "own" => (json!({"indexBuild":"building", "root":top}), Ok(())),
                "missing" => (json!({"indexBuild":"building"}), Err(cjin_ting::TingError::NotReady(NotReady::Incomplete("ccting checkpoint left out: root".into())))),
                _ => unreachable!(),
            };
            fs::write(top.join("note.json"), note.to_string()).unwrap();
            fs::write(top.join("ready.json"), common::ready_status(&top)).unwrap();
            let ting = common::scripted_ting(&top, r#"
case "$1" in
  checkpoint)
    echo checkpoint >> "$DIR/checkpoint-calls"
    if [ "$(wc -l < "$DIR/checkpoint-calls")" -eq 1 ]; then cat "$DIR/note.json"; else echo '{"pending":0,"fresh":true}'; fi ;;
  status) cat "$DIR/ready.json" ;;
  sync|index) echo "$1" >> "$DIR/catch-up-calls" ;;
  *) exit 9 ;;
esac
"#);
            assert_eq!(ting.check_fresh(Instant::now() + Duration::from_secs(3), &BTreeSet::new()), expected, "{row}");
            let count = fs::read_to_string(top.join("checkpoint-calls")).unwrap().lines().count();
            assert_eq!(count, if row == "own" { 2 } else { 1 }, "{row}");
            assert!(!top.join("catch-up-calls").exists(), "{row}");
        }).is_err() { failures.push(row); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn check_fresh_reads_status_before_any_sync() {
    let mut failures = Vec::new();
    for row in ["enclosing", "mismatch", "too-old", "no-project-path", "own", "spelling"] {
        if std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let top = dir.path().join("inner");
            fs::create_dir(&top).unwrap();
            let mut status: Value = serde_json::from_str(&common::ready_status(&top)).unwrap();
            let expected = match row {
                "enclosing" => {
                    status["projectPath"] = json!(dir.path());
                    status["pendingChanges"]["added"] = json!(1);
                    Err(cjin_ting::TingError::NoIndex(top.clone()))
                }
                "mismatch" => {
                    status["worktreeMismatch"] = json!({"indexRoot":"/elsewhere/main"});
                    status["pendingChanges"]["added"] = json!(1);
                    Err(cjin_ting::TingError::NoIndex(top.clone()))
                }
                "too-old" => {
                    status["version"] = json!("1.0.0");
                    Err(cjin_ting::TingError::NotReady(NotReady::TooOld("1.0.0".into())))
                }
                "no-project-path" => {
                    status.as_object_mut().unwrap().remove("projectPath");
                    status["pendingChanges"]["added"] = json!(1);
                    Err(cjin_ting::TingError::NotReady(NotReady::Incomplete("ccting status left out: projectPath".into())))
                }
                "own" => Ok(()),
                "spelling" => {
                    status["projectPath"] = json!(top.join("..").join("inner"));
                    Ok(())
                }
                _ => unreachable!(),
            };
            fs::write(top.join("status.json"), status.to_string()).unwrap();
            let ting = common::scripted_ting(&top, r#"
 echo "$1" >> "$DIR/calls"
 case "$1" in
   status) cat "$DIR/status.json" ;;
   checkpoint)
     if [ -f "$DIR/behind" ]; then echo '{"pending":1,"fresh":false}'; exit 3; fi
     echo '{"pending":0,"fresh":true}' ;;
   sync|index) exit 0 ;;
   *) exit 9 ;;
 esac
"#);
            let own = matches!(row, "own" | "spelling");
            if !own { fs::write(top.join("behind"), "").unwrap(); }
            assert_eq!(ting.check_fresh(Instant::now() + Duration::from_secs(3), &BTreeSet::new()), expected, "{row}");
            let calls = fs::read_to_string(top.join("calls")).unwrap();
            let calls: Vec<_> = calls.lines().collect();
            if !own {
                assert_eq!(calls, ["status"], "{row}");
            } else {
                assert!(calls.starts_with(&["status", "checkpoint"]), "{row}: {calls:?}");
                assert!(!calls.contains(&"sync"), "{row}: {calls:?}");
            }
        }).is_err() { failures.push(row); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn await_ready_checks_status_folder_and_worktree() {
    let mut failures = Vec::new();
    for row in ["enclosing", "other", "missing", "mismatch", "mismatch-null", "mismatch-false", "note-other", "note-own", "note-missing"] {
        if std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let unrelated = tempfile::tempdir().unwrap();
            let top = dir.path().join("inner");
            fs::create_dir(&top).unwrap();
            let ready: Value = serde_json::from_str(&common::ready_status(&top)).unwrap();
            let mut answer = ready.clone();
            let expected = match row {
                "enclosing" => {
                    answer["projectPath"] = json!(dir.path());
                    answer["pendingChanges"]["added"] = json!(1);
                    Err(NotReady::NoIndex)
                }
                "other" => {
                    answer["projectPath"] = json!(unrelated.path());
                    answer["pendingChanges"]["added"] = json!(1);
                    Err(NotReady::NoIndex)
                }
                "missing" => {
                    answer.as_object_mut().unwrap().remove("projectPath");
                    answer["pendingChanges"]["added"] = json!(1);
                    Err(NotReady::Incomplete("ccting status left out: projectPath".into()))
                }
                "mismatch" => {
                    answer["worktreeMismatch"] = json!({"indexRoot":"/elsewhere/main"});
                    answer["pendingChanges"]["added"] = json!(1);
                    Err(NotReady::NoIndex)
                }
                "mismatch-null" => { answer["worktreeMismatch"] = Value::Null; Ok(()) }
                "mismatch-false" => { answer["worktreeMismatch"] = json!(false); Ok(()) }
                "note-other" => { answer = json!({"indexBuild":"building", "root":dir.path()}); Err(NotReady::NoIndex) }
                "note-own" => { answer = json!({"indexBuild":"building", "root":top}); Ok(()) }
                "note-missing" => {
                    answer = json!({"indexBuild":"building"});
                    Err(NotReady::Incomplete("ccting status left out: root".into()))
                }
                _ => unreachable!(),
            };
            fs::write(top.join("first.json"), answer.to_string()).unwrap();
            fs::write(top.join("ready.json"), ready.to_string()).unwrap();
            let ting = common::scripted_ting(&top, r#"
case "$1" in
  status)
    echo status >> "$DIR/status-calls"
    if [ "$(wc -l < "$DIR/status-calls")" -eq 1 ]; then cat "$DIR/first.json"; else cat "$DIR/ready.json"; fi ;;
  *) echo "$1" >> "$DIR/other-calls"; exit 9 ;;
esac
"#);
            assert_eq!(ting.await_ready(Instant::now() + Duration::from_secs(3), &BTreeSet::new()), expected, "{row}");
            let count = fs::read_to_string(top.join("status-calls")).unwrap().lines().count();
            assert_eq!(count, if row == "note-own" { 2 } else { 1 }, "{row}");
            assert!(!top.join("other-calls").exists(), "{row}");
        }).is_err() { failures.push(row); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
