// codechi:test zit
mod stand_ins;

use cjin_store::{Receipt, Receipts};
use stand_ins::{id, ran, Repo};

#[test]
fn a_zit_receipt_over_a_partial_child_is_never_every_test() {
    let mut repo = Repo::new();
    repo.states.insert("a/data.py".into(), "1".into());
    repo.base.insert("a/data.py".into(), "1".into());
    let (first, proved) = repo.prove("zit", Some("a"), false, true);
    assert!(proved.is_ok(), "{proved:?} {}", first.text());
    for level in ["zut", "zit"] {
        assert!(repo.store.latest_receipt("zone:a", level).unwrap().unwrap().complete);
    }
    repo.sparse = vec!["a/data.py".into()];
    repo.states.insert("a/test_new.py".into(), "1".into());
    repo.declared.push(("a/test_new.py".into(), "zut".into()));
    repo.outcomes.insert("py:a/test_new.py::test_new".into(), "pass".into());
    repo.reads.insert("py:a/test_new.py::test_new".into(), vec!["a/data.py".into()]);
    let (report, proved) = repo.prove("zit", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert_eq!(repo.store.latest_receipt("zone:a", "zit").unwrap().unwrap().complete, false, "{}", report.text());
    let (report, proved) = repo.prove("zit", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert!(!report.receipts.iter().any(|line| line.contains("zone:a zit") && line.contains("every test")), "{}", report.text());
    assert!(!ran(&report).iter().any(|id| id == "py:a/test_new.py::test_new"), "{}", report.text());
}

#[test]
fn a_left_out_read_marks_only_the_left_out_path() {
    let mut repo = Repo::new();
    for path in ["a/sub/unit.py", "a/sub/other.py", "a/data.py"] {
        repo.states.insert(path.into(), "1".into());
        repo.base.insert(path.into(), "1".into());
    }
    repo.outcomes.insert("py:a/sub/::lost".into(), "pass".into());
    repo.reads.insert("py:a/sub/::lost".into(), vec!["a/data.py".into()]);
    repo.sparse = vec!["a/data.py".into()];
    repo.edit("a/sub/unit.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert_eq!(report.left_out, [("py:a/sub/::lost".into(), "a/data.py".into())], "{}", report.text());
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert_eq!(receipt.files.get("a/sub/unit.py").map(String::as_str), Some("2"));
    assert_eq!(receipt.files.get("a/sub/other.py").map(String::as_str), Some("1"));
    assert_eq!(receipt.files.get("a/data.py").map(String::as_str), Some(cjin_rows::ABSENT));
    assert_eq!(receipt.complete, false);
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert!(!report.findings.iter().any(|line| line.contains("did not hold")
        && (line.contains("a/sub/unit.py") || line.contains("a/sub/other.py"))), "{}", report.text());
}

#[test]
fn a_partial_receipt_holding_no_test_does_not_answer_for_a_new_test() {
    let mut repo = Repo::new();
    repo.states.insert("a/test_new.py".into(), "1".into());
    repo.declared.push(("a/test_new.py".into(), "zut".into()));
    repo.outcomes.insert("py:a/test_new.py::test_new".into(), "pass".into());
    let code = cjin_repo::FileStates(repo.states.clone()).code_hash(&["a".to_string()]);
    let files = repo.states.iter().filter(|(path, _)| path.starts_with("a/"))
        .map(|(path, state)| (path.clone(), state.clone())).collect();
    let receipt = Receipt::new("zone:a".into(), "zut".into(), code, files, Default::default(), vec![], vec![]).unwrap();
    repo.store.save_receipt(&receipt).unwrap();
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert!(ran(&report).iter().any(|id| id == "py:a/test_new.py::test_new"), "{}", report.text());
    assert!(!report.receipts.iter().any(|line| line.contains("0 tests")), "{}", report.text());
}

#[test]
fn a_new_undeclared_test_file_ting_did_not_guess_is_picked_at_its_levels() {
    let mut repo = Repo::new();
    repo.states.insert("a/check_new.py".into(), "1".into());
    repo.outcomes.insert("py:a/check_new.py::check_new".into(), "pass".into());
    let (report, proved) = repo.prove("rit", None, false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert_eq!(ran(&report).iter().filter(|id| *id == "py:a/check_new.py::check_new").count(), 1, "{}", report.text());
    for (node, level) in [("zone:a", "zut"), (cjin_nodes::ROOT, "rit")] {
        let receipt = repo.store.latest_receipt(node, level).unwrap().unwrap();
        assert!(receipt.tests.iter().any(|test| test.test == "py:a/check_new.py::check_new"), "{}", report.text());
    }
}

#[test]
fn an_undeclared_test_in_no_zone_with_no_level_above_the_zones_is_named_and_left_out() {
    let mut repo = Repo::new();
    repo.levels = Some(vec!["zut".into(), "zit".into()]);
    repo.edit("a/src.py", "2");
    repo.states.insert("top/check_new.py".into(), "1".into());
    repo.outcomes.insert("py:top/check_new.py::check_new".into(), "pass".into());
    let (report, proved) = repo.prove("zit", None, false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert_eq!(report.findings.iter().filter(|line| line.contains("top/check_new.py") && line.contains("no level to run at")).count(), 1, "{}", report.text());
    assert!(!ran(&report).iter().any(|id| id == "py:top/check_new.py::check_new"), "{}", report.text());
    assert_eq!(repo.store.latest_receipt("zone:a", "zit").unwrap().unwrap().complete, true, "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.contains("zone:a") && line.contains("were left out")), "{}", report.text());
}

#[test]
fn a_partial_newest_receipt_picks_only_its_listed_tests_with_no_holding_result() {
    let mut repo = Repo::new();
    repo.outcomes.insert(id("a/test_three.py"), "skipped".into());
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap().complete, false, "{}", report.text());
    repo.outcomes.insert(id("a/test_three.py"), "pass".into());
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert_eq!(ran(&report), ["py:a/test_three.py::test_three"], "{}", report.text());
    assert!(report.answered.iter().any(|(case, _)| case.id == "py:a/test_one.py::test_one"), "{}", report.text());
}

#[test]
fn a_node_with_no_receipt_picks_its_listed_tests_with_no_holding_result() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    for test in ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three"] {
        assert!(ran(&report).iter().any(|id| id == test), "missing {test}: {}", report.text());
    }
}
