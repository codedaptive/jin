// codechi:test rit
mod stand_ins;
use cjin_report::Report;
use cjin_store::Receipts;
use stand_ins::{ran, Repo};

const LIVE: &str = "py:a/test_one.py::test_one";

fn fixture() -> Repo {
    let mut repo = Repo::new();
    repo.ignored.push(LIVE.into());
    repo.listing_rows = true;
    repo.edit("a/src.py", "2");
    repo
}

fn prove(repo: &Repo, full: bool) -> Report {
    let (report, result) = repo.prove("zut", Some("a"), false, full);
    result.unwrap();
    report
}

#[test]
fn receipt_never_counts_ignored_and_only_a_stored_pass_spares_it_when_asked() {
    for asked in [false, true] {
        let mut repo = fixture();
        repo.include_ignored = asked;
        let first = prove(&repo, true);
        assert_eq!(first.exit, 0, "{}", first.text());
        if asked {
            assert!(ran(&first).contains(&LIVE.into()));
        } else {
            assert_eq!(ran(&first), ["py:a/test_three.py::test_three"]);
            assert_eq!(first.findings.iter().filter(|line| line.as_str() ==
                "1 ignored test not run; --include-ignored to run them").count(), 1);
        }
        let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
        assert!(receipt.complete);
        assert_eq!(receipt.tests.iter().map(|t| t.test.as_str()).collect::<Vec<_>>(), ["py:a/test_three.py::test_three"]);
        repo.include_ignored = true;
        let second = prove(&repo, false);
        if asked {
            assert!(second.ran.is_empty());
            assert_eq!(second.receipts.len(), 1);
        } else {
            assert_eq!(ran(&second), [LIVE], "{}", second.text());
            assert!(second.receipts.is_empty());
        }
    }
}

#[test]
fn failure_is_stored_as_error_and_only_blocks_when_asked() {
    let mut repo = fixture();
    prove(&repo, true);
    repo.include_ignored = true;
    repo.outcomes.insert(LIVE.into(), "fail".into());
    let failed = prove(&repo, false);
    assert_eq!(ran(&failed), [LIVE]);
    assert_eq!(failed.ran[0].outcome, "error");
    repo.include_ignored = false;
    let unasked = prove(&repo, false);
    assert_eq!(unasked.exit, 0);
    assert_eq!(unasked.receipts.len(), 1);
    assert!(unasked.ran.is_empty() && unasked.pending.is_empty());
    let (proven, result) = repo.proven("zut", Some("a"));
    result.unwrap();
    assert_eq!(proven.exit, 0, "{}", proven.text());
    repo.include_ignored = true;
    let asked = prove(&repo, false);
    assert!(asked.receipts.is_empty() && asked.ran.is_empty());
    assert!(asked.answered.iter().any(|(case, answer)| case.id == LIVE && answer.outcome == "error"));
}

#[test]
fn unasked_reach_forgets_the_pass_but_a_plan_does_not() {
    let mut repo = fixture();
    repo.reads.insert(LIVE.into(), Vec::new());
    repo.include_ignored = true;
    assert!(ran(&prove(&repo, true)).contains(&LIVE.into()));
    repo.include_ignored = false;
    repo.edit("a/src.py", "3");
    repo.prove("zut", Some("a"), true, false).1.unwrap();
    repo.edit("a/src.py", "2");
    repo.include_ignored = true;
    assert_eq!(prove(&repo, false).receipts.len(), 1);
    repo.edit("a/src.py", "3");
    repo.include_ignored = false;
    let unasked = prove(&repo, false);
    assert!(!ran(&unasked).contains(&LIVE.into()));
    assert_eq!(unasked.exit, 0);
    repo.include_ignored = true;
    assert_eq!(ran(&prove(&repo, false)), [LIVE]);
}

#[test]
fn uncertain_ignored_reach_spares_only_a_pass_with_unrelated_reads() {
    for (name, reads, rerun) in [
        ("unrelated", vec!["a/test_three.py".into()], false),
        ("no reads", vec![], true),
        ("own file", vec!["a/test_one.py".into()], true),
    ] {
        let mut repo = fixture();
        repo.uncertain.push("a/test_one.py".into());
        if reads.is_empty() {
            repo.outside.insert("a/test_one.py".into(), "1".into());
        }
        repo.reads.insert(LIVE.into(), reads);
        repo.include_ignored = true;
        assert!(ran(&prove(&repo, true)).contains(&LIVE.into()));
        repo.edit("a/src.py", "3");
        repo.include_ignored = false;
        assert!(!ran(&prove(&repo, false)).contains(&LIVE.into()));
        repo.include_ignored = true;
        let asked = prove(&repo, false);
        assert_eq!(ran(&asked).contains(&LIVE.into()), rerun, "{name}: {}", asked.text());
    }
}

#[test]
fn asked_missing_ignored_id_is_dropped_and_reported() {
    let mut repo = fixture();
    repo.listing_rows = false;
    repo.include_ignored = true;
    repo.reaches.clear();
    assert!(ran(&prove(&repo, true)).contains(&LIVE.into()));
    repo.outcomes.remove(LIVE);
    repo.edit("a/src.py", "3");
    let asked = prove(&repo, false);
    assert_eq!(asked.exit, 0, "{}", asked.text());
    assert!(asked.findings.iter().any(|line| line.starts_with("py:a/test_one.py::test_one was picked (")
        && line.contains("), but no listing names it now")), "{}", asked.text());
}

#[test]
fn unasked_matching_receipt_still_reports_ignored_count_once() {
    let repo = fixture();
    prove(&repo, true);
    let held = prove(&repo, false);
    assert_eq!(held.receipts.len(), 1);
    assert_eq!(held.findings.iter().filter(|line| line.as_str() ==
        "1 ignored test not run; --include-ignored to run them").count(), 1);
}

#[test]
fn ignored_test_in_an_undeclared_cargo_file_is_reported_once() {
    let mut repo = Repo::new();
    let file = "a/tests/skip.rs";
    let test = "rs:a/test/skip::test_skip";
    repo.undeclared.push(file.into());
    repo.texts.insert(file.into(), "#[test]\n#[ignore]\nfn test_skip() {}\n".into());
    repo.states.insert(file.into(), "1".into());
    repo.base.insert(file.into(), "1".into());
    repo.inline.insert(test.into(), file.into());
    repo.outcomes.insert(test.into(), "pass".into());
    repo.ignored.push(test.into());
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(report.exit, 0, "{}", report.text());
    let lines: Vec<_> = report.findings.iter().filter(|line| line.contains("ignored")).map(String::as_str).collect();
    assert_eq!(lines, ["1 ignored test not run; --include-ignored to run them"], "{}", report.text());
}

#[test]
fn asked_plan_runs_touched_undeclared_file_with_only_ignored_tests() {
    let mut repo = fixture();
    repo.undeclared.push("a/helper.py".into());
    repo.edit("a/helper.py", "1");
    repo.ignored.push("py:a/helper.py::test_helper".into());
    repo.outcomes.insert("py:a/helper.py::test_helper".into(), "pass".into());
    prove(&repo, true);
    repo.edit("a/helper.py", "2");
    repo.include_ignored = true;
    let (plan, result) = repo.prove("zut", Some("a"), true, false);
    result.unwrap();
    assert!(plan.refusal.is_none(), "{}", plan.text());
    assert!(plan.planned.iter().any(|line| line.contains("the tests in a/helper.py, which declares no level")), "{}", plan.text());
}

#[test]
fn unasked_read_alone_forgets_the_ignored_pass() {
    let mut repo = fixture();
    repo.reaches.clear();
    repo.include_ignored = true;
    assert!(ran(&prove(&repo, true)).contains(&LIVE.into()));
    repo.include_ignored = false;
    repo.edit("a/src.py", "3");
    let unasked = prove(&repo, false);
    assert_eq!(unasked.exit, 0);
    assert!(!ran(&unasked).contains(&LIVE.into()));
    repo.include_ignored = true;
    let asked = prove(&repo, false);
    assert!(ran(&asked).contains(&LIVE.into()), "{}", asked.text());
}

macro_rules! ignored_count {
    ($name:ident, $plan:expr, $extra:expr) => {
        #[test]
        fn $name() {
            let mut repo = fixture();
            repo.ignored.extend($extra.map(String::from));
            prove(&repo, true);
            let (report, result) = repo.prove("zut", Some("a"), $plan, false);
            result.unwrap();
            let lines: Vec<_> = report.findings.iter().filter(|line| line.contains("--include-ignored")).collect();
            assert_eq!(lines, ["1 ignored test not run; --include-ignored to run them"], "{}", report.text());
        }
    };
}

ignored_count!(unasked_zut_excludes_ignored_zit, false, Some("py:a/test_two.py::test_two"));
ignored_count!(unasked_plan_counts_stored_ignored_once, true, None::<&str>);
