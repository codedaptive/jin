// codechi:test zit
mod stand_ins;
use cjin_report::Report;
use stand_ins::Repo;

fn picked(report: &Report) -> Vec<String> {
    let mut picked: Vec<String> = report.ran.iter().map(|r| r.case.id.clone()).chain(report.answered.iter().map(|(case, _)| case.id.clone())).collect();
    picked.sort();
    picked
}

#[test]
fn a_receipt_from_a_folder_ahead_of_this_one_is_not_its_receipt() {
    let mut repo = Repo::new();
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.head = Some("c2".into());
    repo.ancestors.insert("c1".into());
    repo.edit("a/src.py", "2");
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.head = Some("r1".into());
    repo.edit("a/src.py", "1");
    repo.edit("a/unreached.txt", "1");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert!(picked(&report).is_empty(), "{}", report.text());
}

#[test]
fn an_ancestor_receipt_beats_a_newer_one_that_is_not() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.head = Some("c2".into());
    repo.ancestors.insert("c1".into());
    repo.edit("a/src.py", "1");
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.head = Some("r1".into());
    repo.edit("a/unreached.txt", "1");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert_eq!(picked(&report), ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three"], "{}", report.text());
}

#[test]
fn a_receipt_with_no_commit_is_never_the_base() {
    let mut repo = Repo::new();
    repo.head = None;
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.head = Some("c1".into());
    repo.base.insert("a/src.py".into(), "0".into());
    repo.edit("a/unreached.txt", "1");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert_eq!(picked(&report), ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three"], "{}", report.text());
}

#[test]
fn an_ancestry_question_git_cannot_answer_is_exit_4() {
    let mut repo = Repo::new();
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.head = Some("c2".into());
    repo.git_fails.insert("is_ancestor", "fatal: bad object".into());
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(result.as_ref().is_err_and(|error| error.starts_with("4:") && error.contains("fatal: bad object")), "{result:?}; {}", report.text());
    assert!(report.ran.is_empty(), "{}", report.text());
}

#[test]
fn a_receipt_for_the_same_code_still_answers_from_any_folder() {
    let mut repo = Repo::new();
    repo.head = Some("c2".into());
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.head = Some("r1".into());
    repo.base.insert("a/src.py".into(), "0".into());
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert!(report.ran.is_empty(), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert_eq!(report.held, 2, "{}", report.text());
}
