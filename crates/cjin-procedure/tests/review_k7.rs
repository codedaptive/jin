// codechi:test rit
//! One test per fix of the k7 review that the procedure carries, against the stand-ins; each fails on the k7 code.
mod stand_ins;
use stand_ins::{id, ran, Repo};

/// Zone `a` proved once with `a/test_one.py` passing (a partial receipt), then fully with `a/test_three.py` failing:
/// the failure blocks the full run, so the partial receipt for the code now is the newest.
fn failed_after_a_partial_receipt() -> Repo {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let (first, _) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(ran(&first), [id("a/test_one.py")], "{}", first.text());
    repo.outcomes.insert(id("a/test_three.py"), "fail".into());
    let (full, _) = repo.prove("zut", Some("a"), false, true);
    assert_eq!(full.exit, 1, "{}", full.text());
    repo
}

#[test]
fn proven_does_not_trust_a_receipt_over_a_stored_failure_it_left_out() {
    let repo = failed_after_a_partial_receipt();
    let (report, result) = repo.proven("zut", Some("a"));
    result.unwrap();
    assert_eq!(report.exit, 1, "proven trusted the partial receipt: {}", report.text());
    let stop = report.stop_line.as_deref().unwrap_or_else(|| panic!("{}", report.text()));
    assert!(stop.contains(&id("a/test_three.py")) && stop.contains("stored fail"), "{}", report.text());
    assert!(stop.contains("is partial: it holds 1 tests; the rest are not proven"), "{}", report.text());
    assert_eq!(report.text().lines().last(), Some(stop), "{}", report.text());
}

#[test]
fn a_stored_failure_answers_when_no_listing_names_its_test_now() {
    let mut repo = failed_after_a_partial_receipt();
    repo.outcomes.remove(&id("a/test_three.py"));
    let (report, _) = repo.prove("zut", Some("a"), false, false);
    assert!(report.answered.iter().any(|(case, answer)| case.id == id("a/test_three.py") && answer.outcome == "fail"),
        "the stored failure dropped out with its listing: {}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
}

#[test]
fn r56_a_zone_level_test_in_no_zone_runs_above_with_both_fixes() {
    let mut repo = Repo::new();
    repo.states.insert("lib/test_loose.py".into(), "1".into());
    repo.declared = vec![("lib/test_loose.py".into(), "zut".into())];
    repo.outcomes.insert(id("lib/test_loose.py"), "pass".into());
    repo.roots.push("lib".into());
    let (report, proved) = repo.prove("rit", None, false, false);
    proved.unwrap();
    assert!(report.refusal.is_none(), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(report.findings.iter().any(|line| line.contains("lib/test_loose.py declares level zut, a zone level, but lies in no zone")), "{}", report.text());
    assert!(ran(&report).contains(&id("lib/test_loose.py")), "{}", report.text());
    assert!(report.findings.iter().any(|l| l.contains("add its path to the zone") && l.contains("codechi:test rit")));
}

#[test]
fn the_tests_above_the_zones_are_collected_no_wider_than_the_selection() {
    let mut repo = Repo::new();
    repo.roots = vec![".".into()];
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("rit", None, false, false);
    proved.unwrap();
    assert!(ran(&report).contains(&id("top/test_all.py")), "{}", report.text());
    let listed = repo.listed.lock().unwrap().clone();
    assert!(!listed.contains(&"py:.".to_string()), "the root at the top was collected whole for the repository node: {listed:?}");
    assert!(listed.contains(&"py:top/test_all.py".to_string()), "{listed:?}");
}

#[test]
fn jobs_reach_the_preparation_of_the_build() {
    let mut repo = Repo::new();
    repo.jobs = 3;
    repo.edit("a/src.py", "2");
    repo.prove("zut", Some("a"), false, false).1.unwrap();
    assert_eq!(*repo.prepared.lock().unwrap(), [3]);
}

#[test]
fn a_lock_file_that_appears_does_not_make_a_result_stale() {
    let mut repo = Repo::new();
    repo.probes.insert(id("a/test_one.py"), vec!["a/Cargo.lock".into()]);
    repo.edit("a/src.py", "2");
    let (first, _) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(ran(&first), [id("a/test_one.py")], "{}", first.text());
    repo.states.insert("a/Cargo.lock".into(), "1".into());
    let (second, _) = repo.prove("zut", Some("a"), false, false);
    assert!(!ran(&second).contains(&id("a/test_one.py")), "a lock file that appeared made a result stale: {}", second.text());
    assert_eq!(second.exit, 0, "{}", second.text());
}

#[test]
fn the_planned_size_counts_only_current_unanswered_tests() {
    let mut repo = Repo::new();
    repo.listing_rows = true;
    repo.reads.insert(id("a/test_three.py"), vec!["a/data.txt".into()]);
    repo.outcomes.insert(id("a/test_three.py"), "fail".into());
    let (full, _) = repo.prove("zut", Some("a"), false, true);
    assert_eq!(full.exit, 1, "{}", full.text());
    repo.edit("a/src.py", "2");
    let (plan, _) = repo.prove("zut", Some("a"), true, false);
    let size = plan.size.clone().unwrap_or_default();
    assert!(size.contains("the listings name 1 test more,"), "a test its stored failure answers was counted: {size}");
}

#[test]
fn the_planned_size_does_not_count_a_listing_that_is_no_longer_current() {
    let mut repo = Repo::new();
    repo.listing_rows = true;
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.edit("a/test_three.py", "2");
    let (plan, _) = repo.prove("zut", Some("a"), true, false);
    let size = plan.size.clone().unwrap_or_default();
    assert!(size.contains("a/test_three.py") && size.contains("is not yet known"), "{size}");
}
