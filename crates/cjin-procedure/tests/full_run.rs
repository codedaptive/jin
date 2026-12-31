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
    cjin_store::Inventories::save_inventory_needing(&repo.store, "py:a", "listing", &[Row::new(WT, "a/src.py", "1")],
        std::slice::from_ref(&test), &[], Some(&Default::default())).unwrap();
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

#[test]
fn a_quiet_zone_whose_receipt_rests_on_a_forgotten_pass_is_visited_and_runs_it() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|name, _| name == &test);
    let (first, result) = repo.prove("zut", None, false, true);
    result.unwrap();
    assert!(first.ran.iter().any(|run| run.case.id == test && run.outcome == "pass"), "{}", first.text());
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(receipt.tests.iter().any(|held| held.test == test), "{}", first.text());

    repo.bounded.push(test.clone());
    let (stopped, result) = repo.prove("zut", None, false, true);
    assert!(result.unwrap().launched > 0, "{}", stopped.text());
    assert!(stopped.pending.iter().any(|(case, _)| case.id == test), "{}", stopped.text());
    assert!(repo.store.observations_of(std::slice::from_ref(&test)).unwrap().is_empty(), "{}", stopped.text());

    repo.bounded.clear();
    let (after, result) = repo.prove("zut", None, false, false);
    result.unwrap();
    assert!(ran(&after).contains(&test), "quiet zone was not visited: {}", after.text());
    assert!(!after.answered.iter().any(|(case, answer)| case.id == test && answer.outcome == "pass"), "{}", after.text());
    let forgotten = first.ran.iter().find(|run| run.case.id == test).map(|run| run.result_id.clone()).unwrap();
    assert!(!forgotten.is_empty(), "{}", first.text());
    assert!(!repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap().tests.iter().any(|held| held.result == forgotten), "{}", after.text());
}

#[test]
fn a_crash_after_launch_under_full_leaves_no_stored_pass_to_answer() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|name, _| name == &test);
    repo.edit("a/src.py", "2");
    let (first, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert!(first.ran.iter().any(|run| run.case.id == test && run.outcome == "pass" && !run.result_id.is_empty()), "{}", first.text());

    repo.kill = Some(test.clone());
    let crashed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| repo.prove("zut", Some("a"), false, true)));
    assert!(crashed.is_err());
    assert!(!repo.store.observations_of(std::slice::from_ref(&test)).unwrap().values().flatten()
        .any(|observation| observation.outcome == "pass"));

    repo.kill = None;
    let (after, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert!(ran(&after).contains(&test), "{}", after.text());
    assert!(!after.answered.iter().any(|(case, answer)| case.id == test && answer.outcome == "pass"), "{}", after.text());
}

#[test]
fn a_stop_after_launch_under_full_leaves_no_stored_pass_to_answer() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|name, _| name == &test);
    repo.edit("a/src.py", "2");
    let (first, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert!(first.ran.iter().any(|run| run.case.id == test && run.outcome == "pass" && !run.result_id.is_empty()), "{}", first.text());

    repo.bounded.push(test.clone());
    let (full, result) = repo.prove("zut", Some("a"), false, true);
    assert!(result.unwrap().launched > 0, "{}", full.text());
    assert!(full.pending.iter().any(|(case, _)| case.id == test), "{}", full.text());
    let remaining = repo.store.observations_of(std::slice::from_ref(&test)).unwrap();

    repo.bounded.clear();
    let (after, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert!(!after.receipts.iter().any(|line| line.contains("zone:a zut") && line.contains("holds")), "{}", after.text());
    assert!(ran(&after).contains(&test) || after.answered.iter().any(|(case, answer)| case.id == test && answer.outcome != "pass"), "{}", after.text());
    assert!(remaining.is_empty(), "{}", full.text());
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
    assert!(!after.findings.iter().any(|line| line.contains(&receipt_id[..12]) && line.contains("written")), "{}", after.text());
    assert!(after.findings.iter().any(|line| line.contains(&receipt_id[..12]) && line.contains("no longer holds") && line.contains("is no longer stored")), "{}", after.text());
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

mod only_results_before_the_call_are_replaced {
    use super::*;

    #[test]
    fn a_pass_then_a_fail_at_two_levels_in_one_full_call_is_a_dispute() {
        let mut repo = Repo::new();
        let test = id("a/test_odd.py");
        repo.outcomes.clear();
        repo.undeclared.push("a/test_odd.py".into());
        repo.outcomes.insert(test.clone(), "pass".into());
        repo.pass_first.push(test.clone());
        repo.base.insert("a/test_odd.py".into(), "1".into());
        repo.edit("a/test_odd.py", "2");
        let (full, result) = repo.prove("rit", None, false, true);
        result.unwrap();
        assert_eq!(full.ran.iter().filter(|run| run.case.id == test).map(|run| run.outcome.as_str()).collect::<Vec<_>>(),
            ["pass", "fail"], "{}", full.text());
        let observations = repo.store.observations_of(std::slice::from_ref(&test)).unwrap();
        let outcomes: Vec<_> = observations.values().flatten().map(|observation| observation.outcome.as_str()).collect();
        assert!(outcomes.contains(&"pass") && outcomes.contains(&"fail"), "{outcomes:?}; {}", full.text());
        let (after, result) = repo.prove("rit", None, false, false);
        result.unwrap();
        assert_eq!(after.exit, 1, "{}", after.text());
        assert!(after.answered.iter().any(|(case, answer)| case.id == test && answer.outcome == "disputed"), "{}", after.text());
    }

    #[test]
    fn a_test_run_at_two_levels_under_full_leaves_no_pre_call_result_on_either_key() {
        let mut probe = Repo::new();
        let mut repo = Repo::new();
        let test = id("a/test_odd.py");
        for setup in [&mut probe, &mut repo] {
            setup.outcomes.clear();
            setup.outcomes.insert(test.clone(), "pass".into());
            setup.undeclared.push("a/test_odd.py".into());
            setup.base.insert("a/test_odd.py".into(), "1".into());
            setup.edit("a/test_odd.py", "2");
            setup.edit("a/src.py", "2");
            setup.edit("b/src.py", "2");
            setup.reaches.insert("a/src.py".into(), vec!["a/test_odd.py".into()]);
            setup.reaches.insert("b/src.py".into(), vec!["a/test_odd.py".into()]);
        }
        let (earlier, result) = probe.prove("rit", None, false, true);
        result.unwrap();
        assert_eq!(ran(&earlier), ["py:a/test_odd.py::test_odd", "py:a/test_odd.py::test_odd"], "{}", earlier.text());
        let keys: Vec<_> = earlier.ran.iter().map(|run| cjin_rows::registration_key(&run.rows)).collect();
        assert_ne!(keys[0], keys[1], "{}", earlier.text());
        let mut old_ids = Vec::new();
        for i in [1, 0] {
            old_ids.push(repo.store.save_run(&cjin_store::SavedRun {
                test: &test, key: &keys[i], rows: &earlier.ran[i].rows,
                duration_ms: 5, platform: "test", outcome: "fail", output: "", caller: "prove", group: None,
            }).unwrap());
        }
        let before = repo.store.observations_of(std::slice::from_ref(&test)).unwrap();
        assert_eq!(before.len(), 2);
        assert_eq!(before.values().flatten().count(), 2);

        let (full, result) = repo.prove("rit", None, false, true);
        result.unwrap();
        assert_eq!(ran(&full), ["py:a/test_odd.py::test_odd", "py:a/test_odd.py::test_odd"], "{}", full.text());
        let after = repo.store.observations_of(std::slice::from_ref(&test)).unwrap();
        assert_eq!(after.len(), 2, "{}", full.text());
        assert_eq!(after.values().flatten().count(), 2, "{}", full.text());
        for i in 0..2 {
            let on_key = &after[&(test.clone(), keys[i].clone())];
            assert_eq!(on_key.len(), 1, "{}", full.text());
            assert_eq!(on_key[0].id, full.ran[i].result_id, "{}", full.text());
            assert_eq!(on_key[0].outcome, "pass", "{}", full.text());
            assert!(!old_ids.contains(&on_key[0].id), "{}", full.text());
        }
    }

    #[test]
    fn a_full_call_cut_by_a_stop_keeps_the_unrun_tests_stored_result() {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        let (first, result) = repo.prove("zut", Some("a"), false, true);
        result.unwrap();
        assert_eq!(first.ran.len(), 2, "{}", first.text());
        repo.budget = Some(1);
        let (full, result) = repo.prove("zut", Some("a"), false, true);
        result.unwrap();
        assert_eq!(full.ran.len(), 1, "{}", full.text());
        assert_eq!(full.exit, 5, "{}", full.text());
        let unrun = first.ran.iter().find(|run| !ran(&full).contains(&run.case.id)).unwrap();
        assert!(repo.store.observations_of(std::slice::from_ref(&unrun.case.id)).unwrap().values().flatten()
            .any(|observation| observation.id == unrun.result_id), "{}", full.text());
    }

    #[test]
    fn an_unusable_newest_result_says_was_not_known() {
        let mut repo = Repo::new();
        let test = id("a/test_one.py");
        repo.outcomes.retain(|name, _| name == &test);
        repo.edit("a/src.py", "2");
        let (first, result) = repo.prove("zut", Some("a"), false, true);
        result.unwrap();
        assert!(ran(&first).contains(&test), "{}", first.text());
        repo.newest_unusable.push(test.clone());
        let (full, result) = repo.prove("zut", Some("a"), false, true);
        result.unwrap();
        assert!(full.ran.iter().any(|run| run.case.id == test && run.outcome == "pass"), "{}", full.text());
        assert!(full.findings.iter().any(|line| line == "py:a/test_one.py::test_one: was not known, now pass (full run: asked)."), "{}", full.text());
    }

    #[test]
    fn unreadable_held_result_does_not_refuse_a_receipt() {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        let (first, result) = repo.prove("zut", Some("a"), false, true);
        result.unwrap();
        let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
        assert!(!receipt.tests.is_empty(), "{}", first.text());
        repo.unreadable = Some("record cannot be read".into());
        let (after, result) = repo.prove("zut", Some("a"), false, false);
        result.unwrap();
        assert!(!after.findings.iter().any(|line| line.contains("is no longer stored") || line.contains("results it rests on cannot be read")), "{}", after.text());
        assert!(after.receipts.iter().any(|line| line.contains("holds")), "{}", after.text());
    }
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
