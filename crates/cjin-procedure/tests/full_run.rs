// codechi:test rit
mod stand_ins;

use cjin_rows::{Row, CLAIM, WT};
use cjin_store::Receipts;
use stand_ins::{id, ran, Repo};
use std::sync::{Arc, atomic::AtomicU64};

#[test]
fn stored_failure_past_the_check_deadline_is_replaced_under_full() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|t, _| t == &test);
    for file in ["a/claim_one.py", "a/claim_two.py"] {
        repo.states.insert(file.into(), "1".into());
        repo.base.insert(file.into(), "1".into());
    }
    cjin_store::Observations::save_run(&repo.store, &cjin_store::SavedRun {
        test: &test, key: "stored", rows: &[
            Row::new(CLAIM, "a/claim_one.py", "1"),
            Row::new(CLAIM, "a/claim_two.py", "1"),
        ], duration_ms: 1, platform: "test", outcome: "fail", output: "", caller: "prove", group: None,
    }).unwrap();
    cjin_store::Inventories::save_inventory(&repo.store, "py:a", "listing", &[Row::new(WT, "a/src.py", "1")], &[test.clone()], &[]).unwrap();
    let clock = Arc::new(AtomicU64::new(0));
    repo.clock_jump = Some(("a/claim_one.py".into(), clock.clone()));
    let (full, result) = repo.prove_on_clock(&clock);
    result.unwrap();
    assert!(ran(&full).contains(&test), "{}", full.text());
    assert_eq!(full.exit, 0, "{}", full.text());

    repo.clock_jump = None;
    let (after, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert_eq!(after.exit, 0, "{}", after.text());
    assert!(!after.answered.iter().any(|(case, answer)| case.id == test && answer.outcome != "pass"), "{}", after.text());
}

#[test]
fn stored_failure_reruns_under_full() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.outcomes.insert(id("a/test_one.py"), "fail".into());
    let (first, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(first.ran.iter().any(|run| run.case.id == id("a/test_one.py") && run.outcome == "fail"), "{}", first.text());
    assert_eq!(first.exit, 1, "{}", first.text());

    repo.outcomes.insert(id("a/test_one.py"), "pass".into());
    let (full, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap();
    assert!(ran(&full).contains(&id("a/test_one.py")), "{}", full.text());
    assert!(!full.answered.iter().any(|(case, _)| case.id == id("a/test_one.py")), "{}", full.text());
    assert_eq!(full.exit, 0, "{}", full.text());
    assert!(full.findings.iter().any(|line| line.contains("was failure, now pass")), "{}", full.text());

    let (after, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(!after.answered.iter().any(|(case, answer)| case.id == id("a/test_one.py") && answer.outcome != "pass"), "{}", after.text());
    assert!(!ran(&after).contains(&id("a/test_one.py")), "{}", after.text());
    assert_eq!(after.exit, 0, "{}", after.text());
}

#[test]
fn stored_pass_and_receipt_do_not_answer_under_full() {
    let repo = Repo::new();
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap();
    assert_eq!(ran(&first), [id("a/test_one.py"), id("a/test_three.py")], "{}", first.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap().complete);

    let (full, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap();
    assert_eq!(ran(&full), [id("a/test_one.py"), id("a/test_three.py")], "{}", full.text());
    assert!(full.answered.is_empty(), "{}", full.text());
    assert!(!full.receipts.iter().any(|line| line.contains("zone:a zut") && line.contains("holds")), "{}", full.text());
    assert_eq!(full.exit, 0, "{}", full.text());
}

#[test]
fn undeclared_test_with_stored_result_runs_under_rit_full() {
    let mut repo = Repo::new();
    repo.undeclared.push("a/test_odd.py".into());
    repo.outcomes.insert(id("a/test_odd.py"), "pass".into());
    repo.base.insert("a/test_odd.py".into(), "1".into());
    repo.edit("a/test_odd.py", "2");
    let (first, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(ran(&first).contains(&id("a/test_odd.py")), "{}", first.text());
    assert_eq!(first.exit, 0, "{}", first.text());

    let (full, proved) = repo.prove("rit", Some("a"), false, true);
    proved.unwrap();
    assert!(ran(&full).contains(&id("a/test_odd.py")), "{}", full.text());
    assert!(!full.answered.iter().any(|(case, _)| case.id == id("a/test_odd.py")), "{}", full.text());
}
