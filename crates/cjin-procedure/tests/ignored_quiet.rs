// codechi:test zit
mod stand_ins;
use cjin_report::Report;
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
fn quiet_zone_runs_an_ignored_test_once_when_asked() {
    let mut repo = fixture();
    assert!(!ran(&prove(&repo, true)).contains(&LIVE.into()));
    repo.base = repo.states.clone();
    repo.include_ignored = true;
    let asked = prove(&repo, false);
    assert_eq!(ran(&asked), [LIVE], "{}", asked.text());
    assert_eq!(asked.exit, 0);
    let again = prove(&repo, false);
    assert_eq!(again.exit, 0);
    assert!(again.ran.is_empty());
}

#[test]
fn quiet_repository_runs_an_ignored_test_when_asked() {
    let mut repo = Repo::new();
    let test = "py:top/test_all.py::test_all";
    repo.ignored.push(test.into());
    repo.listing_rows = true;
    let (first, proved) = repo.prove("rit", None, false, true);
    proved.unwrap();
    assert!(!ran(&first).contains(&test.into()), "{}", first.text());
    repo.base = repo.states.clone();
    let (quiet, proved) = repo.prove("rit", None, false, false);
    proved.unwrap();
    assert!(quiet.ran.is_empty(), "{}", quiet.text());
    repo.include_ignored = true;
    let (asked, proved) = repo.prove("rit", None, false, false);
    proved.unwrap();
    assert_eq!(ran(&asked), [test], "{}", asked.text());
    assert_eq!(asked.exit, 0, "{}", asked.text());
}
