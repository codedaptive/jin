// codechi:test rit
//! The k12 review's procedure items and ruling 81, against the stand-ins; each fails on the k12 code.
mod stand_ins;
use cjin_rows::{registration_key, Row, WT};
use cjin_store::Inventories;
use stand_ins::{id, ran, Repo};

/// k12 review, list one (starred): a stored failure that still answers for the code is checked before `prove`
/// succeeds, though moving the base past the edit leaves no difference and no receipt.
#[test]
fn a_stored_failure_is_checked_when_moving_the_base_leaves_no_difference_and_no_receipt() {
    let mut repo = Repo::new();
    let one = id("a/test_one.py");
    repo.outcomes.insert(one.clone(), "fail".into());
    repo.edit("a/src.py", "2");
    let (first, _) = repo.prove("zut", Some("a"), false, false);
    assert!(ran(&first).contains(&one) && first.exit != 0, "{}", first.text());
    repo.base = repo.states.clone();
    let (again, proved) = repo.prove("zut", None, false, false);
    proved.unwrap();
    assert_ne!(again.exit, 0, "a stored failure for the code now was passed over: {}", again.text());
    assert!(again.text().contains(&one), "{}", again.text());
}

#[test]
fn a_listing_failure_is_kept_per_target() {
    let mut repo = Repo::new();
    repo.roots = vec![String::new()];
    repo.failed_reads.insert("py:b".into(), vec!["b/src.py".into()]);
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    let (_, first) = repo.prove("zut", None, false, false);
    assert!(first.err().unwrap().contains("b does not compile"));
    repo.edit("a/src.py", "3");
    repo.prove("zut", Some("a"), false, false).1.unwrap();
    let (plan, _) = repo.prove("zut", Some("b"), true, false);
    assert!(plan.findings.iter().any(|f| f.contains("zone:b: the tests of py:b cannot be known: its listing failed: b does not compile")),
        "a listing of zone a cleared zone b's failure: {}", plan.text());
    assert_eq!(plan.exit, 0, "{}", plan.text());
}

#[test]
fn r81_a_test_ting_cannot_place_runs_with_its_target_at_the_level_its_files_share() {
    let mut repo = Repo::new();
    let lost = "py:b/::lost".to_string();
    repo.outcomes.insert(lost.clone(), "pass".into());
    repo.edit("b/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("b"), false, false);
    proved.unwrap();
    assert!(ran(&report).contains(&lost), "{}", report.text());
    assert!(report.findings.iter().any(|f| f.contains("Ting could not place 1 listed tests") && f.contains("Ting's index, not the repository")),
        "{}", report.text());

    let rows = [Row::new(WT, "b/test_b.py", "1")];
    repo.store.save_inventory("py:b", &registration_key(&rows), &rows, &[id("b/test_b.py"), lost.clone()], &[]).unwrap();
    repo.listed.lock().unwrap().clear();
    repo.edit("b/src.py", "3");
    let (cached, proved) = repo.prove("zut", Some("b"), false, false);
    proved.unwrap();
    assert!(!repo.listed.lock().unwrap().iter().any(|root| root == "py:b"));
    assert!(ran(&cached).contains(&lost), "{}", cached.text());
    assert!(!cached.findings.iter().any(|f| f.contains("Ting could not place")), "{}", cached.text());
}

#[test]
fn trial5_a_test_ting_cannot_place_takes_the_level_of_the_declared_file_its_runner_says_holds_it() {
    let mut repo = Repo::new();
    let lost = "py:a/::lost".to_string();
    repo.outcomes.insert(lost.clone(), "pass".into());
    repo.holders.insert(lost.clone(), "a/test_one.py".into());
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(ran(&report).contains(&lost), "{}", report.text());
    assert!(!report.findings.iter().any(|f| f.contains("different levels")), "{}", report.text());
    let (report, proved) = repo.prove("zit", Some("a"), false, false);
    proved.unwrap();
    assert!(!ran(&report).contains(&lost), "{}", report.text());
    // A stored failure of the unplaced test still blocks zut (ruling 43).
    repo.outcomes.insert(lost.clone(), "fail".into());
    repo.edit("a/src.py", "3");
    let (fail_report, _) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(fail_report.exit, 1, "{}", fail_report.text());
    let (again, _) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(again.exit, 1, "stored failure of unplaced test with declared holder was missed: {}", again.text());
}

/// Ruling 81: when the declared test files of its target declare different levels, the test is left out and named,
/// and the receipt is partial.
#[test]
fn r81_a_test_whose_target_has_files_at_two_levels_is_left_out_and_named() {
    let mut repo = Repo::new();
    let lost = "py:a/::lost".to_string();
    repo.outcomes.insert(lost.clone(), "pass".into());
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(!ran(&report).contains(&lost), "{}", report.text());
    assert!(report.findings.iter().any(|f| f.starts_with("py:a/::lost is left out") && f.contains("different levels (zit, zut)")),
        "{}", report.text());
    assert!(report.findings.iter().any(|f| f.contains("zone:a zut") && f.contains("(partial)")), "{}", report.text());
}
