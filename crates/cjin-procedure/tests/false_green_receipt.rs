// codechi:test zit
mod stand_ins;

use cjin_store::{Receipt, Receipts};
use stand_ins::{ran, Repo};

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
    let zit = repo.store.latest_receipt("zone:a", "zit").unwrap().unwrap().id();
    repo.sparse = vec!["a/data.py".into()];
    repo.states.insert("a/test_new.py".into(), "1".into());
    repo.declared.push(("a/test_new.py".into(), "zut".into()));
    repo.outcomes.insert("py:a/test_new.py::test_new".into(), "pass".into());
    repo.reads.insert("py:a/test_new.py::test_new".into(), vec!["a/data.py".into()]);
    let (report, proved) = repo.prove("zit", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert_eq!(report.left_out, [("py:a/test_new.py::test_new".to_string(), "a/data.py".to_string())], "{}", report.text());
    assert_eq!(report.exit, 4, "{}", report.text());
    assert_eq!(repo.store.latest_receipt("zone:a", "zit").unwrap().unwrap().id(), zit, "{}", report.text());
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
    assert_eq!(report.left_out, [("py:a/sub/::lost".to_string(), "a/data.py".to_string())], "{}", report.text());
    assert_eq!(report.exit, 4, "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{}", report.text());
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert_eq!(report.left_out, [("py:a/sub/::lost".to_string(), "a/data.py".to_string())], "{}", report.text());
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
    repo.save_receipt_now(&receipt);
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert!(!report.text().contains(&format!("receipt {} no longer holds", &receipt.id()[..12])), "{}", report.text());
    assert!(report.text().contains(&format!("receipt {}", &receipt.id()[..12])), "{}", report.text());
    assert!(ran(&report).iter().any(|id| id == "py:a/test_new.py::test_new"), "{}", report.text());
    assert!(!report.receipts.iter().any(|line| line.contains("0 tests")), "{}", report.text());
}

#[test]
fn a_partial_receipt_runs_a_new_test_in_a_file_with_a_held_test() {
    let mut repo = Repo::new();
    let old = "py:a/test_pair.py::test_old";
    let new = "py:a/test_pair.py::test_new";
    repo.states.insert("a/test_pair.py".into(), "1".into());
    repo.declared.push(("a/test_pair.py".into(), "zut".into()));
    repo.outcomes.insert(old.into(), "pass".into());
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    assert!(proved.is_ok(), "{proved:?} {}", first.text());
    assert!(ran(&first).iter().any(|id| id == old), "{}", first.text());
    let mut receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    receipt.tests.retain(|test| test.test == old);
    assert_eq!(receipt.tests.len(), 1);
    receipt.complete = false;
    repo.save_receipt_now(&receipt);
    repo.outcomes.insert(new.into(), "pass".into());
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert!(ran(&report).iter().any(|id| id == new), "{}", report.text());
    assert!(!ran(&report).iter().any(|id| id == old), "{}", report.text());
    assert!(report.text().contains(&format!("receipt {}", &receipt.id()[..12])), "{}", report.text());
}

#[test]
fn a_partial_receipt_holding_no_undeclared_test_picks_the_new_file() {
    let mut repo = Repo::new();
    repo.texts.insert("a/check_new.py".into(), "import a\n".into());
    repo.states.insert("a/check_new.py".into(), "1".into());
    repo.undeclared.push("a/check_new.py".into());
    repo.outcomes.insert("py:a/check_new.py::check_new".into(), "pass".into());
    let code = cjin_repo::FileStates(repo.states.clone()).code_hash(&["a".to_string()]);
    let files = repo.states.iter().filter(|(path, _)| path.starts_with("a/"))
        .map(|(path, state)| (path.clone(), state.clone())).collect();
    let receipt = Receipt::new("zone:a".into(), "zut".into(), code, files, Default::default(), vec![], vec![]).unwrap();
    repo.save_receipt_now(&receipt);
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert!(ran(&report).iter().any(|id| id == "py:a/check_new.py::check_new"), "{}", report.text());
}

#[test]
fn a_failing_new_undeclared_test_never_enters_a_receipt() {
    let mut repo = Repo::new();
    repo.texts.insert("a/check_new.py".into(), "import a\n".into());
    repo.states.insert("a/check_new.py".into(), "1".into());
    repo.outcomes.insert("py:a/check_new.py::check_new".into(), "fail".into());
    let (report, proved) = repo.prove("rit", None, false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert_ne!(report.exit, 0, "{}", report.text());
    assert!(ran(&report).iter().any(|id| id == "py:a/check_new.py::check_new"), "{}", report.text());
    for (node, level) in [(cjin_nodes::ROOT, "rit"), ("zone:a", "zut")] {
        assert!(repo.store.latest_receipt(node, level).unwrap().is_none(), "{node} {level}: {}", report.text());
    }
}

#[test]
fn a_new_undeclared_test_file_ting_did_not_guess_is_picked_at_its_levels() {
    let mut repo = Repo::new();
    repo.texts.insert("a/check_new.py".into(), "import a\n".into());
    repo.states.insert("a/check_new.py".into(), "1".into());
    repo.outcomes.insert("py:a/check_new.py::check_new".into(), "pass".into());
    let (report, proved) = repo.prove("rit", None, false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert_eq!(ran(&report).iter().filter(|id| *id == "py:a/check_new.py::check_new").count(), 1, "{}", report.text());
    assert_eq!(report.findings.iter().filter(|line| *line == "a/check_new.py declares no level. Add this line on its first lines, before any code (an attribute such as #![cfg(unix)] is code): # codechi:test <level>, <level> one of zut, zit, rit. Until then it runs at every level its place allows.").count(), 1, "{}", report.text());
    for (node, level) in [("zone:a", "zut"), (cjin_nodes::ROOT, "rit")] {
        let receipt = repo.store.latest_receipt(node, level).unwrap().unwrap();
        assert!(receipt.tests.iter().any(|test| test.test == "py:a/check_new.py::check_new"), "{node} {level}: {}", report.text());
    }
}

fn no_zone_repo() -> Repo {
    let mut repo = Repo::new();
    repo.levels = Some(vec!["zut".into(), "zit".into()]);
    repo.edit("a/src.py", "2");
    repo.texts.insert("top/check_new.py".into(), "import top\n".into());
    repo.states.insert("top/check_new.py".into(), "1".into());
    repo.outcomes.insert("py:top/check_new.py::check_new".into(), "pass".into());
    repo
}

macro_rules! feedback_listing_failures {
    ($($name:ident: $field:ident),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = no_zone_repo();
            repo.$field = vec!["py:top/check_new.py".into()];
            let (report, proved) = repo.prove("zit", None, false, false);
            assert!(proved.is_ok(), "{proved:?} {}", report.text());
            assert_eq!(report.exit, 0, "{}", report.text());
            assert!(report.refusal.is_none(), "{}", report.text());
            for level in ["zut", "zit"] {
                assert!(repo.store.latest_receipt("zone:a", level).unwrap().is_some(), "{}", report.text());
            }
            assert_eq!(report.findings.iter().filter(|line| line.contains("py:top/check_new.py")).count(), 1, "{}", report.text());
        })+
    };
}

feedback_listing_failures! {
    faulting_feedback_listing_does_not_change_the_proof: faulting,
    fatal_feedback_listing_does_not_change_the_proof: broken,
}

#[test]
fn a_no_zone_test_with_an_unlisted_level_is_named_and_left_out() {
    let mut repo = no_zone_repo();
    repo.texts.insert("top/check_new.py".into(), "# codechi:test unit\nimport top\n".into());
    let (report, proved) = repo.prove("zit", None, false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    let findings: Vec<_> = report.findings.iter().filter(|line| line.contains("top/check_new.py")).collect();
    assert_eq!(findings.len(), 1, "{}", report.text());
    assert!(findings[0].contains("declares level unit, which jin.toml does not list"), "{}", report.text());
    assert!(findings[0].contains("paths = [..., \"top/check_new.py\"]"), "{}", report.text());
    assert_eq!(report.findings.iter().filter(|line| line.starts_with("1 test file was left out")).count(), 1, "{}", report.text());
    assert!(!ran(&report).iter().any(|id| id == "py:top/check_new.py::check_new"), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
}

#[test]
fn two_no_zone_undeclared_tests_are_counted_in_one_plural_line() {
    let mut repo = no_zone_repo();
    repo.texts.insert("top/check_other.py".into(), "import top\n".into());
    repo.states.insert("top/check_other.py".into(), "1".into());
    repo.outcomes.insert("py:top/check_other.py::check_other".into(), "pass".into());
    let (report, proved) = repo.prove("zit", None, false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    for file in ["top/check_new.py", "top/check_other.py"] {
        assert_eq!(report.findings.iter().filter(|line| line.contains(file)).count(), 1, "{}", report.text());
    }
    assert_eq!(report.findings.iter().filter(|line| line.starts_with("2 test files were left out")).count(), 1, "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
}

#[test]
fn untouched_no_zone_cargo_test_is_outside_scope() {
    let mut repo = Repo::new();
    repo.levels = Some(vec!["zut".into(), "zit".into()]);
    repo.cargo_roots = vec!["a".into(), "top".into()];
    repo.edit("a/src.py", "2");
    for (id, file) in [
        ("rs:top/test/new_check::works", "top/tests/new_check.rs"),
        ("rs:top/test/old_check::works", "top/tests/old_check.rs"),
    ] {
        repo.outcomes.insert(id.into(), "pass".into());
        repo.inline.insert(id.into(), file.into());
        repo.states.insert(file.into(), "1".into());
        repo.texts.insert(file.into(), "#[test] fn works() {}\n".into());
    }
    repo.base.insert("top/tests/old_check.rs".into(), "1".into());
    let (report, proved) = repo.prove("zit", None, false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    let findings: Vec<_> = report.findings.iter().filter(|line| line.contains("top/tests/new_check.rs")).collect();
    assert_eq!(findings.len(), 1, "{}", report.text());
    assert!(findings[0].contains("paths = [..., \"top/tests/new_check.rs\"]"), "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.contains("declare no level; the change does not reach them")), "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.contains("top/tests/old_check.rs")), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
}

#[test]
fn an_undeclared_test_in_no_zone_with_no_level_above_the_zones_is_named_and_left_out() {
    let mut repo = Repo::new();
    repo.levels = Some(vec!["zut".into(), "zit".into()]);
    repo.edit("a/src.py", "2");
    repo.texts.insert("top/check_new.py".into(), "import top\n".into());
    repo.states.insert("top/check_new.py".into(), "1".into());
    repo.outcomes.insert("py:top/check_new.py::check_new".into(), "pass".into());
    let (report, proved) = repo.prove("zit", None, false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert_eq!(report.findings.iter().filter(|line| line.contains("top/check_new.py")).count(), 1, "{}", report.text());
    assert!(report.findings.iter().any(|line| line.contains("top/check_new.py") && line.contains("paths = [..., \"top/check_new.py\"]")), "{}", report.text());
    assert!(!ran(&report).iter().any(|id| id == "py:top/check_new.py::check_new"), "{}", report.text());
    for level in ["zut", "zit"] {
        assert!(repo.store.latest_receipt(cjin_nodes::ROOT, level).unwrap().is_none(), "{}", report.text());
    }
    for (node, level) in [("zone:a", "zut"), ("zone:a", "zit")] {
        let receipt = repo.store.latest_receipt(node, level).unwrap();
        assert!(receipt.is_some(), "{}", report.text());
        let receipt = receipt.unwrap();
        assert!(!receipt.tests.iter().any(|test| test.test == "py:top/check_new.py::check_new"), "{}", report.text());
    }
    assert_eq!(report.findings.iter().filter(|line| line.starts_with("1 test file was left out")).count(), 1, "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.starts_with("zone:a") && line.contains("left out")), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
}

