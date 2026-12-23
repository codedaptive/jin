// codechi:test zit
mod stand_ins;

use stand_ins::{id, Repo};

#[test]
fn ting_error_after_a_launch_keeps_the_launch_count() {
    let mut repo = Repo::new();
    repo.ting_once.push(id("a/test_one.py"));

    let (report, proved, result) = repo.prove_carried("zut", Some("a"), false, true);
    let error = result.expect_err("Ting failure must end the call");
    assert!(error.contains("ting-not-ready"), "{error}");
    assert!(!error.contains("nothing run"), "{error}");
    let started = repo.started_cases.lock().unwrap();
    assert_eq!(*started, [id("a/test_one.py")], "{}", report.text());
    assert_eq!(proved.launched, 1, "{}", report.text());
    assert!(!started.contains(&id("a/test_three.py")), "{}", report.text());
}

#[test]
fn store_unusable_after_a_launch_keeps_the_launch_count() {
    let mut repo = Repo::new();
    repo.unusable_at = Some(("save_runs", "store failed after launch".into()));

    let (report, proved, result) = repo.prove_carried("zut", Some("a"), false, true);
    let error = result.expect_err("unusable store must end the call");
    assert!(error.starts_with("4:"), "{error}");
    assert!(error.contains("store-not-ready"), "{error}");
    assert!(error.contains("results not kept"), "{error}");
    assert!(!error.contains("nothing run"), "{error}");
    let started = repo.started_cases.lock().unwrap();
    assert_eq!(started.len(), 1, "{}", report.text());
    assert_eq!(proved.launched, 1, "{}", report.text());
}
