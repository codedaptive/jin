// codechi:test zit
mod stand_ins;

use stand_ins::{in_order, Repo};
use std::time::Instant;

#[test]
fn fresh_question_stopped_at_bound_stops_without_progress() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.stale = vec!["a/test_one.py".into()];
    repo.bound_at_fresh = true;
    let (report, proved, result) = repo.prove_carried("zut", Some("a"), false, false);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert!(cjin_runner::deadline().is_some_and(|end| end <= Instant::now()));
    assert_eq!(repo.fresh_checks.lock().unwrap().len(), 1);
    assert_eq!(*repo.fresh_until.lock().unwrap(), *repo.awaited.lock().unwrap());
    assert!(repo.fresh_until.lock().unwrap()[0] > cjin_runner::deadline().unwrap());
    assert_eq!(proved.launched, 0);
    assert_eq!(proved.listings_saved, 0);
    assert_eq!(report.exit, 4, "{}", report.text());
    assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{}", report.text());
    assert!(!report.faults.iter().any(|fault| fault.reason == "ting-not-ready"), "{}", report.text());
    let refusal = report.refusal.as_deref().unwrap_or("");
    let wait = format!("the --within bound passed while Jin waited for Ting to be ready for {}; the wait was stopped; Ting last said index.state indexing.", repo.top().display());
    assert_eq!(refusal.lines().collect::<Vec<_>>(), [wait.as_str(), "the bound passed before the first test could be launched; roots not listed: py:a, rs:a."]);
    assert!(in_order(&report.text(), &[&wait, "\nthe bound passed", "0 test runs started, and neither", "tool fault: no-progress"]), "{}", report.text());
    assert_eq!(report.text().matches(&wait).count(), 1, "{}", report.text());
    assert!(!refusal.contains("test runs started") && !refusal.contains("tool fault:"), "{refusal}");
    assert!(report.findings.iter().any(|line| line == "0 test runs started, and neither a finished test nor the whole listing of a root was saved."), "{}", report.text());
    assert!(!report.text().contains("Ting not ready"), "{}", report.text());
    assert!(report.ran.is_empty(), "{}", report.text());
}
