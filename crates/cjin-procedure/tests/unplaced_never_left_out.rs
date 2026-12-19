// codechi:test zit
mod stand_ins;

use cjin_store::Receipts;
use stand_ins::{ran, Repo};

fn repo_with_unplaced_test() -> Repo {
    let mut repo = Repo::new();
    repo.outcomes.insert("py:a/::lost".into(), "pass".into());
    repo.edit("a/src.py", "2");
    repo
}

#[test]
fn unplaced_test_runs_at_lowest_level_after_edit() {
    let repo = repo_with_unplaced_test();
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(ran(&report).iter().any(|test| test == "py:a/::lost"), "{}", report.text());
}

#[test]
fn unplaced_test_runs_once_in_full_higher_level_call() {
    let repo = repo_with_unplaced_test();
    let (report, proved) = repo.prove("zit", Some("a"), false, true);
    proved.unwrap();
    assert_eq!(ran(&report).iter().filter(|test| *test == "py:a/::lost").count(), 1, "{}", report.text());
}

#[test]
fn unplaced_test_is_named_once_and_not_left_out() {
    let repo = repo_with_unplaced_test();
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    let findings: Vec<_> = report.findings.iter().filter(|line| line.contains("Ting could not place")).collect();
    assert_eq!(findings.len(), 1, "{}", report.text());
    assert!(findings[0].contains("py:a/::lost"), "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.contains("is left out")), "{}", report.text());
}

#[test]
fn unplaced_test_is_in_complete_receipt() {
    let repo = repo_with_unplaced_test();
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(receipt.complete, "{}", report.text());
    assert!(receipt.tests.iter().any(|test| test.test == "py:a/::lost"), "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.contains("zone:a") && line.contains("(partial)")), "{}", report.text());
}
