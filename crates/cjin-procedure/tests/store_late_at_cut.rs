// codechi:test zit
mod stand_ins;

use cjin_rows::{Row, GROUP, WT};
use cjin_store::{Inventories, Observations, SavedRun};
use cjin_ting::{NotReady, TingError};
use stand_ins::{id, Repo};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

fn ran_in_child(name: &str) -> bool {
    if std::env::var_os("CJIN_STORE_LATE_CUT_CHILD").is_some() {
        return false;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env("CJIN_STORE_LATE_CUT_CHILD", "1")
        .output().unwrap();
    assert!(output.status.success(), "{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    true
}

fn repo_at_cut(slow: bool) -> Repo {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|id, _| id == &test);
    repo.edit("a/src.py", "2");
    repo.store.save_inventory_needing("py:a", "cached", &[Row::new(WT, "a/src.py", "2")], std::slice::from_ref(&test), &[], None).unwrap();
    let members = [Row::new(WT, "a/src.py", "1")];
    repo.store.save_run(&SavedRun {
        test: &test, key: "stored", rows: &[Row::new(GROUP, "inputs", "hash")], duration_ms: 1,
        platform: "test", outcome: "pass", output: "", caller: "prove", group: Some(("inputs", "hash", &members)),
    }).unwrap();
    repo.placement_errors.insert("pytest".into(), TingError::NotReady(NotReady::StoppedAtBound));
    repo.unusable_at = Some(("groups_of", "disk I/O error".into()));
    if slow {
        repo.reads_window.recovers = Some(false);
        repo.reads_window.usable_while_passed = true;
    }
    repo
}

#[test]
fn late_read_without_progress_ends_no_progress() {
    if ran_in_child("late_read_without_progress_ends_no_progress") {
        return;
    }
    let repo = repo_at_cut(false);
    cjin_runner::bound_invocation(Instant::now() - Duration::from_secs(10));
    let (report, result) = repo.prove_picked_on_clock(&AtomicU64::new(1));
    let text = report.text();
    assert!(repo.reads_window.failure_seen.load(Ordering::SeqCst), "{result:?}: {text}");
    assert_eq!(report.exit, 4, "{result:?}: {text}");
    assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{text}");
    assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{text}");
    assert!(report.late_faults.iter().any(|late| late.fault.reason == "store-not-ready"), "{text}");
    assert!(report.findings.iter().any(|line| line.contains("store not ready, nothing run: disk I/O error")), "{text}");
    assert!(text.lines().last().is_some_and(|line| line.starts_with("tool fault: no-progress;")), "{text}");
}

#[test]
fn slow_read_at_bound_is_not_store_not_ready() {
    if ran_in_child("slow_read_at_bound_is_not_store_not_ready") {
        return;
    }
    let repo = repo_at_cut(true);
    cjin_runner::bound_invocation(Instant::now() - Duration::from_secs(10));
    let (report, result) = repo.prove_picked_on_clock(&AtomicU64::new(1));
    let text = report.text();
    assert!(repo.reads_window.failure_seen.load(Ordering::SeqCst), "{result:?}: {text}");
    assert!(!report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{text}");
    assert!(!report.findings.iter().any(|line| line.contains("store not ready")), "{text}");
}
