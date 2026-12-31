// codechi:test rit
//! Ruling 45 against the stand-ins: a new or changed declared test file in which the runner lists no test.
mod stand_ins;
use cjin_store::Receipts;
use stand_ins::{id, ran, Repo};

/// The repository with a new file `a/test_new.py` declared `zut`, in which the runner lists no test.
fn with_empty_file() -> Repo {
    let mut repo = Repo::new();
    repo.states.insert("a/test_new.py".into(), "1".into());
    repo.declared = vec![("a/test_new.py".into(), "zut".into())];
    repo
}

#[test]
fn r45_a_new_declared_file_with_no_test_is_named() {
    let repo = with_empty_file();
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(report.refusal.is_none(), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    let line = report.findings.iter().find(|l| l.contains("a/test_new.py declares level zut, but the runner lists no test in it")).unwrap();
    for cause in [
        "not wired into the build",
        "collector does not match it",
        "every test in it is ignored",
        "its test target needs features its package does not turn on by default",
    ] {
        assert!(line.contains(cause), "{line}");
    }
    let (causes, fixes) = line.split_once("Fix one of three ways:").unwrap();
    assert!(
        causes.contains(
            "its test target needs features its package does not turn on by default (turn the feature on by default for Jin to prove them)"
        ),
        "{line}"
    );
    assert!(!fixes.contains("turn the feature on"), "{line}");
    assert!(ran(&report).is_empty(), "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some());
}

#[test]
fn r45_a_declared_file_whose_listing_failed_is_blocked_not_refused_as_empty() {
    let mut repo = with_empty_file();
    repo.failing = vec!["py:a".into()];
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?}");
    assert_ne!(report.exit, 0);
}

#[test]
fn r45_the_file_holds_once_the_runner_lists_a_test_in_it() {
    let mut repo = with_empty_file();
    repo.outcomes.insert(id("a/test_new.py"), "pass".into());
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert_eq!(ran(&report), [id("a/test_new.py")], "{}", report.text());
    assert_eq!(report.exit, 0);
}

#[test]
fn r45_a_level_with_no_test_still_holds() {
    let mut repo = Repo::new();
    repo.edit("b/src.py", "2");
    repo.reaches.insert("b/src.py".into(), Vec::new());
    let (report, proved) = repo.prove("zit", Some("b"), false, false);
    proved.unwrap();
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(report.findings.iter().any(|f| f.starts_with("zone:b zit holds with no test")), "{:?}", report.findings);
}
