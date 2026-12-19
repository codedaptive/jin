// codechi:test zit
mod stand_ins;

use cjin_rows::{Row, WT};
use cjin_runner::RunError;
use cjin_store::{Inventories, Observations, SavedRun};
use cjin_ting::{NotReady, TingError};
use stand_ins::{id, Question, Repo};
use std::sync::{Arc, atomic::AtomicU64};

fn pairs(repo: &Repo) -> Vec<(String, String)> {
    repo.fault_lines.lock().unwrap().iter().map(|(tool, reason, _, _)| (tool.clone(), reason.clone())).collect()
}

fn two_stored_tests() -> Repo {
    let mut repo = Repo::new();
    repo.outcomes.clear();
    for file in ["a/test_one.py", "a/test_three.py"] {
        let test = id(file);
        repo.outcomes.insert(test.clone(), "pass".into());
        repo.store.save_run(&SavedRun {
            test: &test, key: "stored", rows: &[Row::new(WT, file, &repo.states[file])],
            duration_ms: 1, platform: "test", outcome: "pass", output: "", caller: "prove", group: None,
        }).unwrap();
    }
    repo.store.save_inventory("py:a", "listing", &[Row::new(WT, "a/src.py", "1")],
        &[id("a/test_one.py"), id("a/test_three.py")], &[]).unwrap();
    repo
}

#[test]
fn prove_logs_runner_fault_and_untraced() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.errors.insert(id("a/test_one.py"), RunError::Pending {
        message: "pending".into(),
        fault: Some("4:x\ntool fault: tool-missing; slower path: the tool installed, then the same command".into()),
        tracer_fault: true, tree_changed: false, retry_on_change: None, reads: vec![],
    });
    repo.prove("zut", None, false, false).1.unwrap();
    assert_eq!(pairs(&repo), [("ccjin".into(), "tool-missing".into()), ("ccjin".into(), "untraced".into())]);
    assert!(repo.fault_lines.lock().unwrap().iter().all(|(_, _, folder, _)| folder == repo.top().to_str().unwrap()));
}

#[test]
fn prove_logs_ting_wide_path() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Question::Fresh, TingError::NotReady(NotReady::Missing)));
    repo.prove("zut", None, false, false).1.unwrap();
    assert_eq!(pairs(&repo), [("ccting".into(), "ting-not-ready".into())]);
}

#[test]
fn prove_logs_check_deadline_once() {
    let mut repo = two_stored_tests();
    let clock = Arc::new(AtomicU64::new(0));
    repo.clock_jump = Some(("a/test_one.py".into(), clock.clone()));
    let (report, result) = repo.prove_on_clock(&clock);
    result.unwrap();
    assert!(report.check_deadline.is_some());
    assert_eq!(pairs(&repo), [("ccjin".into(), "check-deadline".into())]);
}

#[test]
fn prove_logs_store_unusable_once() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.unusable = Some("the database was written by a newer Jin".into());
    repo.prove("zut", Some("a"), false, false).1.unwrap();
    assert_eq!(pairs(&repo), [("ccjin".into(), "store-unusable".into())]);
}

#[test]
fn prove_keeps_fault_lines_across_report_reset() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.faulting = vec!["py:b".into()];
    repo.placement_error = Some(TingError::TooOld("0.9".into()));
    let (report, result) = repo.prove("zut", None, false, false);
    result.unwrap();
    assert_eq!(pairs(&repo), [("ccjin".into(), "listing-timeout".into()), ("ccting".into(), "ting-not-ready".into())]);
    assert!(report.faults.iter().any(|fault| fault.reason == "listing-timeout"));
}

#[test]
fn clean_prove_logs_nothing() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.prove("zut", None, false, false).1.unwrap();
    assert!(pairs(&repo).is_empty());
}
