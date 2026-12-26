// codechi:test zit
mod stand_ins;

use cjin_rows::{Row, WT};
use cjin_store::{Observations, SavedRun};
use stand_ins::{id, Repo};

const TOLD: &str = "Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command.";

fn ran_in_child(name: &str) -> bool {
    if std::env::var_os("CJIN_PROVEN_TOLD_CHILD").is_some() {
        return false;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env("CJIN_PROVEN_TOLD_CHILD", "1")
        .output().unwrap();
    assert!(output.status.success(), "{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    true
}

#[test]
fn proven_fault_met_after_signal_is_late() {
    if ran_in_child("proven_fault_met_after_signal_is_late") {
        return;
    }
    let mut repo = Repo::new();
    repo.reaches.clear();
    let test = id("a/test_one.py");
    repo.outcomes.remove(&test);
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    assert!(result.is_ok(), "{result:?}: {}", first.text());
    assert_eq!(first.exit, 0, "{}", first.text());
    repo.store.save_run(&SavedRun {
        test: &test, key: "held", rows: &[Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])],
        duration_ms: 1, platform: "test", outcome: "error", output: "error", caller: "prove", group: None,
    }).unwrap();
    repo.file_of_error = Some("4:placement failed\ntool fault: git; slower path: retry".into());
    cjin_runner::request_stop();
    let (report, result) = repo.proven("zut", Some("a"));
    let text = report.text();
    assert!(result.is_ok(), "{result:?}: {text}");
    assert_eq!(report.exit, 5, "{text}");
    assert!(report.late_faults.iter().any(|late| late.fault.reason == "git"), "{text}");
    assert_eq!(report.stop_line.as_deref(), Some(TOLD), "{text}");
    assert_eq!(text.lines().last(), Some(TOLD), "{text}");
    assert!(stand_ins::in_order(&text, &["tool fault: git; slower path: retry", TOLD]), "{text}");
    assert!(!text.lines().any(|line| line.starts_with("the bound passed")), "{text}");
}

#[test]
fn proven_told_without_fault_ends_on_told_line() {
    if ran_in_child("proven_told_without_fault_ends_on_told_line") {
        return;
    }
    let repo = Repo::new();
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    assert!(result.is_ok(), "{result:?}: {}", first.text());
    assert_eq!(first.exit, 0, "{}", first.text());
    cjin_runner::request_stop();
    let (report, result) = repo.proven("zut", Some("a"));
    let text = report.text();
    assert!(result.is_ok(), "{result:?}: {text}");
    assert_eq!(report.exit, 5, "{text}");
    assert!(report.faults.is_empty(), "{text}");
    assert_eq!(report.stop_line.as_deref(), Some(TOLD), "{text}");
    assert_eq!(text.lines().last(), Some(TOLD), "{text}");
    assert!(!text.lines().any(|line| line.starts_with("the bound passed")), "{text}");
}
