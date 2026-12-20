// codechi:test rit
mod stand_ins;

use cjin_rows::{Row, CLAIM, WT};
use cjin_store::{Observations, Receipts};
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
    let rows = [
        Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"]),
        Row::new(WT, "a/src.py", "1"),
        Row::new(CLAIM, "a/claim_one.py", "1"),
        Row::new(CLAIM, "a/claim_two.py", "1"),
        Row::isolation("a/test_one.py", &Default::default(), false),
    ];
    repo.store.save_run(&cjin_store::SavedRun {
        test: &test, key: &cjin_rows::registration_key(&rows), rows: &rows,
        duration_ms: 1, platform: "test", outcome: "fail", output: "", caller: "prove", group: None,
    }).unwrap();
    cjin_store::Inventories::save_inventory(&repo.store, "py:a", "listing", &[Row::new(WT, "a/src.py", "1")], std::slice::from_ref(&test), &[]).unwrap();
    let clock = Arc::new(AtomicU64::new(0));
    repo.clock_jump = Some(("a/claim_one.py".into(), clock.clone()));
    let (full, result) = repo.prove_on_clock(&clock);
    result.unwrap();
    assert!(ran(&full).contains(&test), "{}", full.text());
    assert_eq!(full.exit, 0, "{}", full.text());
    assert!(full.findings.iter().any(|line| line.contains("was failure, now pass")), "{}", full.text());

    repo.clock_jump = None;
    let (after, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert_eq!(after.exit, 0, "{}", after.text());
    assert!(!after.answered.iter().any(|(case, answer)| case.id == test && answer.outcome != "pass"), "{}", after.text());
}

#[test]
fn stop_after_launch_keeps_the_stored_failure() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|name, _| name == &test);
    repo.edit("a/src.py", "2");
    repo.outcomes.insert(test.clone(), "fail".into());
    let (first, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert_eq!(first.exit, 1, "{}", first.text());
    assert!(ran(&first).contains(&test), "{}", first.text());

    repo.outcomes.insert(test.clone(), "pass".into());
    repo.bounded.push(test.clone());
    let (stopped, result) = repo.prove("zut", Some("a"), false, true);
    let proved = result.unwrap();
    assert!(proved.launched > 0, "{}", stopped.text());
    assert!(repo.store.observations_of(std::slice::from_ref(&test)).unwrap().values().flatten()
        .any(|observation| observation.outcome != "pass"), "{}", stopped.text());

    repo.bounded.clear();
    let (after, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert_eq!(after.exit, 1, "{}", after.text());
    assert!(after.answered.iter().any(|(case, answer)| case.id == test && answer.outcome == "fail"), "{}", after.text());
}

fn results_on_other_code_stay(cannot_judge: bool) {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|name, _| name == &test);
    repo.edit("a/src.py", "2");
    if cannot_judge {
        for file in ["a/claim_one.py", "a/claim_two.py"] {
            repo.base.insert(file.into(), "1".into());
            repo.edit(file, "2");
            repo.reaches.insert(file.into(), vec!["a/test_one.py".into()]);
        }
    }
    let (first, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    let old_id = first.ran.iter().find(|run| run.case.id == test).unwrap().result_id.clone();
    assert!(!old_id.is_empty(), "{}", first.text());
    repo.edit("a/src.py", "3");
    let clock = Arc::new(AtomicU64::new(0));
    if cannot_judge {
        repo.clock_jump = Some(("a/claim_one.py".into(), clock.clone()));
    }
    let (full, result) = if cannot_judge {
        repo.prove_on_clock(&clock)
    } else {
        repo.prove("zut", Some("a"), false, true)
    };
    result.unwrap();
    assert!(ran(&full).contains(&test), "{}", full.text());
    if cannot_judge {
        assert!(full.check_deadline.is_some(), "{}", full.text());
    }
    assert!(repo.store.observations_of(std::slice::from_ref(&test)).unwrap().values().flatten()
        .any(|observation| observation.id == old_id), "{}", full.text());
}

#[test]
fn results_on_other_code_stay_when_judgeable() {
    results_on_other_code_stay(false);
}

#[test]
fn results_on_other_code_stay_when_claims_unchecked() {
    results_on_other_code_stay(true);
}

#[test]
fn receipt_resting_on_a_replaced_result_no_longer_answers() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|name, _| name == &test);
    repo.edit("a/src.py", "2");
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert!(ran(&first).contains(&test), "{}", first.text());
    let mut receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(receipt.tests.iter().any(|held| held.test == test));
    receipt.level = "zit".into();
    let receipt_id = repo.store.save_receipt(&receipt).unwrap();
    let held_id = receipt.tests.iter().find(|held| held.test == test).unwrap().result.clone();

    let (full, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert!(ran(&full).contains(&test), "{}", full.text());
    assert!(!repo.store.observations_of(std::slice::from_ref(&test)).unwrap().values().flatten()
        .any(|observation| observation.id == held_id));
    let (after, result) = repo.prove("zit", Some("a"), false, false);
    result.unwrap();
    let held_line = format!("receipt {} holds", &receipt_id[..receipt_id.len().min(12)]);
    assert!(!after.receipts.iter().any(|line| line.contains(&held_line)), "{}", after.text());
    assert!(after.findings.iter().any(|line| line.contains(&receipt_id[..12]) && line.contains("no longer holds")), "{}", after.text());
    assert!(ran(&after).contains(&test) || after.answered.iter().any(|(case, _)| case.id == test), "{}", after.text());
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
