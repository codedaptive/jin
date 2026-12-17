// codechi:test rit
//! The k12 review's procedure items and ruling 81, against the stand-ins; each fails on the k12 code.
mod stand_ins;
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

/// k12 review, list one (level.rs): a test picked by its own id that no listing names now, its file unchanged (a
/// regenerated pytest parameter), is refused with the fix, never dropped in silence.
#[test]
fn a_picked_test_no_listing_names_now_is_refused_not_dropped() {
    let mut repo = Repo::new();
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("a/data.json".into(), "1".into());
    }
    let old = "py:a/test_three.py::test_three[1]".to_string();
    repo.outcomes.insert(old.clone(), "pass".into());
    repo.reads.insert(old.clone(), vec!["a/data.json".into()]);
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.outcomes.remove(&old);
    repo.outcomes.insert("py:a/test_three.py::test_three[2]".into(), "pass".into());
    repo.edit("a/data.json", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    let error = proved.err().unwrap_or_default();
    assert!(error.starts_with("3:") && error.contains(&old) && error.contains("no listing names it now"), "{error} {}", report.text());
    assert!(error.contains("cjin prove --level zut --zone a --full"), "{error}");
}

/// k12 review, list one (cases.rs): a listing failure is kept per target, so listing another target of the same
/// runner root does not clear it, and a plan for the failed target still refuses.
#[test]
fn a_listing_failure_is_kept_per_target() {
    let mut repo = Repo::new();
    repo.roots = vec![String::new()];
    repo.failing = vec!["py:b".into()];
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    let (first, _) = repo.prove("zut", None, false, false);
    assert!(first.refusal.as_deref().unwrap_or_default().contains("b cannot be listed"), "{}", first.text());
    repo.edit("a/src.py", "3");
    repo.prove("zut", Some("a"), false, false).1.unwrap();
    let (plan, _) = repo.prove("zut", Some("b"), true, false);
    assert!(plan.refusal.as_deref().unwrap_or_default().contains("zone:b zut: its tests cannot be known"),
        "a listing of zone a cleared zone b's failure: {}", plan.text());
}

/// Ruling 81: a test Ting cannot place in a file belongs to its test target as a whole: it runs when a file of the
/// target changes or is reached, at the level the target's declared test files share, and the count is said.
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
