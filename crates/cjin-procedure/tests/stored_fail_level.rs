// codechi:test zit
mod stand_ins;
use cjin_store::Receipts;
use stand_ins::{ran, Repo};

const LOW: &str = "rs:a/test/suite::low";
const HIGH: &str = "rs:a/test/suite::slow";
const FOLDER: &str = "a/tests/";

fn repo(high_in_folder: bool) -> Repo {
    let mut repo = Repo::new();
    for (test, file, level) in [(LOW, "a/tests/low.rs", "zit"), (HIGH, "a/tests/high.rs", "rit")] {
        repo.declared.push((file.into(), level.into()));
        repo.states.insert(file.into(), "1".into());
        repo.base.insert(file.into(), "1".into());
        repo.inline.insert(test.into(), file.into());
        repo.outcomes.insert(test.into(), "pass".into());
        repo.reads.insert(test.into(), vec![]);
    }
    if high_in_folder {
        repo.reads.insert(HIGH.into(), vec!["a/src.py".into()]);
        repo.inline.insert(HIGH.into(), FOLDER.into());
    }
    repo
}

fn zit_receipt(repo: &Repo, low: bool, text: &str) {
    let receipt = repo.store.latest_receipt("zone:a", "zit").unwrap().unwrap_or_else(|| panic!("no zit receipt: {text}"));
    let held: Vec<&str> = receipt.tests.iter().map(|t| t.test.as_str()).collect();
    assert!(held.contains(&LOW) == low && !held.contains(&HIGH), "{held:?} {text}");
}

fn names_fail(text: &str, test: &str) -> bool {
    text.lines().any(|line| line.contains(test)
        && (line.starts_with("answered fail ") || line.starts_with("ran fail ") || line.contains("has a stored fail")))
}

#[test]
fn a_rit_test_whose_stored_fail_names_its_file_is_not_picked_at_zit_when_its_location_is_lost() {
    let mut repo = repo(false);
    repo.outcomes.insert(HIGH.into(), "fail".into());
    let (rit, _) = repo.prove("rit", None, false, true);
    assert!(ran(&rit).contains(&HIGH.to_string()) && rit.exit == 1, "{}", rit.text());
    repo.inline.insert(HIGH.into(), FOLDER.into());
    repo.edit("a/src.py", "2");
    let (zit, _) = repo.prove("zit", Some("a"), false, false);
    let text = zit.text();
    assert!(zit.exit == 0 && !ran(&zit).contains(&HIGH.to_string()) && !names_fail(&text, HIGH), "{text}");
    assert!(zit.findings.iter().all(|f| !f.contains("not trusted")), "{text}");
    zit_receipt(&repo, true, &text);
}

#[test]
fn a_stored_fail_pick_the_listing_places_in_a_higher_level_file_does_not_run() {
    let mut repo = repo(true);
    repo.outcomes.insert(HIGH.into(), "fail".into());
    let (first, _) = repo.prove("zit", Some("a"), false, true);
    assert!(ran(&first).contains(&HIGH.to_string()) && first.exit == 1, "{}", first.text());
    repo.placed_on_listing.insert(HIGH.into(), "a/tests/high.rs".into());
    repo.edit("a/src.py", "2");
    let (zit, _) = repo.prove("zit", Some("a"), false, false);
    let text = zit.text();
    assert!(zit.exit == 0 && !ran(&zit).contains(&HIGH.to_string()) && !names_fail(&text, HIGH), "{text}");
    zit_receipt(&repo, false, &text);
}

#[test]
fn a_rit_test_with_stored_reads_is_not_picked_at_zit_when_its_location_is_lost() {
    let mut repo = repo(false);
    repo.reads.insert(HIGH.into(), vec!["a/src.py".into()]);
    let (rit, proved) = repo.prove("rit", None, false, true);
    proved.unwrap();
    assert!(ran(&rit).contains(&HIGH.to_string()), "{}", rit.text());
    repo.inline.insert(HIGH.into(), FOLDER.into());
    repo.edit("a/src.py", "2");
    let (zit, proved) = repo.prove("zit", Some("a"), false, false);
    proved.unwrap();
    assert!(!ran(&zit).contains(&HIGH.to_string()), "{}", zit.text());
    zit_receipt(&repo, true, &zit.text());
}

#[test]
fn a_zit_test_stored_fail_still_answers_at_zit() {
    let mut repo = repo(false);
    repo.outcomes.insert(LOW.into(), "fail".into());
    let (first, _) = repo.prove("zit", Some("a"), false, true);
    assert!(ran(&first).contains(&LOW.to_string()) && first.exit == 1, "{}", first.text());
    repo.edit("a/src.py", "2");
    let (zit, _) = repo.prove("zit", Some("a"), false, false);
    assert!(zit.exit == 1 && names_fail(&zit.text(), LOW), "{}", zit.text());
}
