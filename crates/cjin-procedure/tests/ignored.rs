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
    assert!(unasked.ran.is_empty());
    assert_eq!(unasked.exit, 0);
    repo.include_ignored = true;
    assert_eq!(ran(&prove(&repo, false)), [LIVE]);
}
