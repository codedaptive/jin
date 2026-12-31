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

fn names_a_left_out_test(line: &str) -> bool {
    line.replace("a test in no zone is named and left out", "").contains("left out")
}

#[test]
fn unplaced_and_undeclared_tests_in_no_zone_share_the_left_out_count() {
    let mut repo = Repo::new();
    repo.levels = Some(vec!["zut".into(), "zit".into()]);
    repo.cargo_roots = vec!["".into()];
    repo.edit("a/src.py", "2");
    repo.texts.insert("top/check_new.py".into(), "import top\n".into());
    repo.states.insert("top/check_new.py".into(), "1".into());
    repo.outcomes.insert("py:top/check_new.py::check_new".into(), "pass".into());
    repo.inline.insert("rs:/test/lost::lost".into(), "top/lost/".into());
    repo.outcomes.insert("rs:/test/lost::lost".into(), "pass".into());
    let (report, proved) = repo.prove("zit", None, false, true);
    proved.unwrap();
    assert!(report.findings.iter().any(|line| line.contains("Ting could not place") && line.contains("rs:/test/lost::lost")), "{}", report.text());
    assert!(report.findings.iter().any(|line| line.starts_with("top/check_new.py declares no level")), "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.starts_with("1 test was left out")), "{}", report.text());
    assert_eq!(report.findings.iter().filter(|line| line.starts_with("2 tests were left out")).count(), 1, "{}", report.text());
}

#[test]
fn zone_ask_does_not_count_unplaced_tests_in_no_zone_as_left_out() {
    let mut repo = Repo::new();
    repo.levels = Some(vec!["zut".into(), "zit".into()]);
    repo.cargo_roots = vec!["".into()];
    repo.edit("a/src.py", "2");
    repo.inline.insert("rs:/test/lost::lost".into(), "top/lost/".into());
    repo.outcomes.insert("rs:/test/lost::lost".into(), "pass".into());
    let (report, proved) = repo.prove("zit", Some("a"), false, true);
    proved.unwrap();
    let findings: Vec<_> = report.findings.iter().filter(|line| line.contains("Ting could not place")).collect();
    assert_eq!(findings.len(), 1, "{}", report.text());
    assert!(findings[0].contains("rs:/test/lost::lost"), "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.starts_with("1 test was left out") || line.contains("tests were left out")), "{}", report.text());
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
fn unplaced_cargo_target_without_declared_tests_is_not_product_code() {
    for (test, folder) in [("rs:a/unit/a::lost", "a/src/")] {
        let mut repo = Repo::new();
        repo.inline.insert(test.into(), folder.into());
        repo.outcomes.insert(test.into(), "pass".into());
        repo.undeclared.push("a/src/plain_tests.rs".into());
        repo.states.insert("a/src/plain_tests.rs".into(), "2".into());
        repo.base.insert("a/src/plain_tests.rs".into(), "1".into());
        let (report, proved) = repo.prove("zut", Some("a"), false, false);
        proved.unwrap();
        assert!(report.findings.iter().any(|line| line.contains("Ting could not place") && line.contains(test)), "{}", report.text());
        assert!(!report.findings.iter().any(|line| line.starts_with(&format!("{folder} holds "))), "{}", report.text());
    }
}

#[test]
fn unplaced_test_is_in_complete_receipt() {
    let repo = repo_with_unplaced_test();
    let (report, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap();
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(receipt.complete, "{}", report.text());
    assert!(receipt.tests.iter().any(|test| test.test == "py:a/::lost"), "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.contains("zone:a") && line.contains("(partial)")), "{}", report.text());
}

#[test]
fn unplaced_test_runs_when_ting_is_not_ready() {
    let mut repo = repo_with_unplaced_test();
    repo.ting_fails = Some((stand_ins::Question::Fresh, cjin_ting::TingError::NotReady(
        cjin_ting::NotReady::Incomplete("3 files unparsed".into()),
    )));
    let (report, proved) = repo.prove("zut", None, false, true);
    proved.unwrap();
    assert!(report.wide.is_none(), "{}", report.text());
    assert_eq!(ran(&report), ["py:a/::lost", "py:a/test_one.py::test_one", "py:a/test_three.py::test_three", "py:b/test_b.py::test_b"], "{}", report.text());
    assert!(!report.findings.iter().any(|line| names_a_left_out_test(line) || line.contains("cannot be told")), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
}

#[test]
fn unplaced_test_runs_when_target_has_no_declared_level() {
    let mut repo = Repo::new();
    repo.states.insert("a/sub/unit.py".into(), "1".into());
    repo.base.insert("a/sub/unit.py".into(), "1".into());
    repo.outcomes.insert("py:a/sub/::lost".into(), "pass".into());
    repo.edit("a/sub/unit.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(ran(&report).iter().any(|test| test == "py:a/sub/::lost"), "{}", report.text());
    let findings: Vec<_> = report.findings.iter().filter(|line| line.contains("Ting could not place")).collect();
    assert_eq!(findings.len(), 1, "{}", report.text());
    assert!(findings[0].contains("py:a/sub/::lost"), "{}", report.text());
    assert!(!report.findings.iter().any(|line| names_a_left_out_test(line)), "{}", report.text());
}

#[test]
fn unplaced_test_of_an_undeclared_target_belongs_to_the_zone_and_the_repository() {
    let mut repo = Repo::new();
    repo.states.insert("a/sub/unit.py".into(), "1".into());
    repo.base.insert("a/sub/unit.py".into(), "1".into());
    repo.outcomes.insert("py:a/sub/::lost".into(), "pass".into());
    repo.edit("a/sub/unit.py", "2");
    let (report, proved) = repo.prove("rit", None, false, true);
    proved.unwrap();
    assert!(ran(&report).iter().any(|test| test == "py:a/sub/::lost"), "{}", report.text());
    let receipt = repo.store.latest_receipt(cjin_nodes::ROOT, "rit").unwrap().unwrap();
    assert!(receipt.tests.iter().any(|test| test.test == "py:a/sub/::lost"), "{}", report.text());
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(receipt.tests.iter().any(|test| test.test == "py:a/sub/::lost"), "{}", report.text());
    assert!(!report.findings.iter().any(|line| names_a_left_out_test(line)), "{}", report.text());
}

#[test]
fn unplaced_cargo_unit_run_is_shared_by_zone_and_repository() {
    let mut repo = Repo::new();
    let test = "rs:a/unit/a::lost";
    repo.inline.insert(test.into(), "a/src/".into());
    repo.outcomes.insert(test.into(), "pass".into());
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("rit", None, false, true);
    proved.unwrap();
    assert_eq!(ran(&report).iter().filter(|id| *id == test).count(), 1, "{}", report.text());
    let root = repo.store.latest_receipt(cjin_nodes::ROOT, "rit").unwrap();
    assert!(root.as_ref().is_some_and(|receipt| receipt.tests.iter().any(|held| held.test == test)), "{}", report.text());
    let zone = repo.store.latest_receipt("zone:a", "zut").unwrap();
    assert!(zone.as_ref().is_some_and(|receipt| receipt.complete && receipt.tests.iter().any(|held| held.test == test)), "{}", report.text());
    assert!(!report.findings.iter().any(|line| names_a_left_out_test(line)), "{}", report.text());
}

#[test]
fn unplaced_cargo_unit_in_no_zone_is_named_left_out() {
    let mut repo = Repo::new();
    let test = "rs:/unit/lost::lost";
    repo.levels = Some(vec!["zut".into(), "zit".into()]);
    repo.cargo_roots = vec!["".into()];
    repo.edit("a/src.py", "2");
    repo.inline.insert(test.into(), "src/".into());
    repo.outcomes.insert(test.into(), "pass".into());
    let (report, proved) = repo.prove("zit", None, false, true);
    proved.unwrap();
    assert!(report.findings.iter().any(|line| line.contains("Ting could not place") && line.contains(test)), "{}", report.text());
    assert!(report.findings.iter().any(|line| line.starts_with("1 test was left out")), "{}", report.text());
}
