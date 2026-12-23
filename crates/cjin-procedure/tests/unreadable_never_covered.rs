// codechi:test zit
mod stand_ins;

use cjin_store::{Observations, Receipts};
use stand_ins::{id, ran, Repo};

fn failing_repo() -> (Repo, String) {
    let test = id("a/test_two.py");
    let mut repo = Repo::new();
    repo.states.insert("a/other.py".into(), "1".into());
    repo.base.insert("a/other.py".into(), "1".into());
    repo.outcomes.insert(test.clone(), "fail".into());
    repo.outputs.insert(test.clone(), "assertion failed".into());
    let (first, proved) = repo.prove("zit", Some("a"), false, true);
    assert!(proved.is_ok(), "first proof: {proved:?}; {}", first.text());
    assert_eq!(first.exit, 1, "{}", first.text());
    assert!(first.ran.iter().any(|run| run.case.id == test && run.outcome == "fail"), "{}", first.text());
    assert!(repo.store.latest_receipt("zone:a", "zit").unwrap().is_none());
    repo.edit("a/other.py", "2");
    (repo, test)
}

fn unreadable_failure_is_picked(newest_unusable: bool) {
    let (mut repo, test) = failing_repo();
    let observations = || repo.store.observations_of(std::slice::from_ref(&test)).unwrap();
    let before = observations().values().flatten().count();
    if newest_unusable {
        repo.newest_unusable.push(test.clone());
    } else {
        repo.unreadable_output = Some("result output cannot be read".into());
    }
    let (report, proved) = repo.prove("zit", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?}; {}", report.text());
    assert!(ran(&report).contains(&test), "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    let run = report.ran.iter().find(|run| run.case.id == test).unwrap();
    assert_eq!(run.outcome, "fail", "{}", report.text());
    let saved = observations();
    assert_eq!(saved.values().flatten().count(), before + 1);
    assert!(saved.values().any(|runs| runs.last().is_some_and(|obs| obs.id == run.result_id)));
    assert!(run.why.iter().any(|why| why.contains("Jin cannot read")), "{:?}", run.why);
    assert!(!run.why.iter().any(|why| why.starts_with("reached")), "{:?}", run.why);
    assert!(repo.store.latest_receipt("zone:a", "zit").unwrap().is_none(), "{}", report.text());
    let (after, proven) = repo.proven("zit", Some("a"));
    assert!(proven.is_ok(), "{proven:?}; {}", after.text());
    assert_eq!(after.exit, 1, "{}", after.text());
    let text = after.text();
    assert!(text.lines().last().is_some_and(|line| line.starts_with("not proven: zone:a")), "{text}");
    assert!(text.lines().rev().nth(1).is_some_and(|line| line.ends_with("exit 1")), "{text}");
}

fn unusable_store_stops(mid_call: bool) {
    let (mut repo, _) = failing_repo();
    let reason = if mid_call { "store read deadline passed" } else { "the database was written by a newer Jin" };
    if mid_call {
        repo.unusable_at = Some(("groups_of", reason.into()));
    } else {
        repo.unusable = Some(reason.into());
    }
    let (report, proved) = repo.prove("zit", Some("a"), false, false);
    assert_eq!(proved.err(), Some(format!("4:store not ready, nothing run: {reason}\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first")));
    assert!(report.ran.is_empty(), "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zit").unwrap().is_none());
}

#[test]
fn p_a_newest_unusable() {
    unreadable_failure_is_picked(true);
}

#[test]
fn p_b_output_unreadable() {
    unreadable_failure_is_picked(false);
}

#[test]
fn unreadable_failure_without_a_runner_result_is_an_error() {
    let (mut repo, test) = failing_repo();
    repo.newest_unusable.push(test.clone());
    repo.silent.push(test.clone());
    let (report, proved) = repo.prove("zit", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?}; {}", report.text());
    assert!(report.ran.iter().any(|run| run.case.id == test && run.outcome == "error"), "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zit").unwrap().is_none(), "{}", report.text());
}

#[test]
fn receipt_read_latch_stops_before_placement() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    assert!(proved.is_ok(), "{proved:?}; {}", first.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some());
    repo.edit("a/src.py", "1");
    repo.unusable_at = Some(("receipt_for", "store read deadline passed".into()));
    let fault = cjin_cases::ToolFault::new("placement", "list tests with the runner");
    repo.file_of_error = Some(fault.error("cannot locate test file"));
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(proved.err().as_deref(), Some("4:store not ready, nothing run: store read deadline passed\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"));
    assert!(report.ran.is_empty(), "{}", report.text());
}

#[test]
fn bound_after_unusable_receipt_does_not_restart_wide() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.unusable_at = Some(("receipt_for", "store read deadline passed".into()));
    repo.placement_error = Some(cjin_ting::TingError::Other(
        "ccting placement was stopped at the bound --within gave this invocation".into(),
    ));
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(proved.err().as_deref(), Some("4:store not ready, nothing run: store read deadline passed\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"));
    assert!(report.ran.is_empty(), "{}", report.text());
}

#[test]
fn ting_not_ready_and_whole_store_unusable_stop_without_running() {
    let (mut repo, _) = failing_repo();
    repo.ting_fails = Some((stand_ins::Question::Fresh, cjin_ting::TingError::NotReady(cjin_ting::NotReady::Silent(10))));
    repo.unusable = Some("the database was written by a newer Jin".into());
    let (report, proved) = repo.prove("zit", Some("a"), false, false);
    let error = proved.unwrap_err();
    assert_eq!(error, "4:Ting not ready, nothing run: Ting did not answer within 10 s\ntool fault: ting-not-ready; slower path: The same command once Ting is ready");
    assert!(report.ran.is_empty(), "{}", report.text());
}

#[test]
fn w1_whole_store_unusable() {
    unusable_store_stops(false);
}

#[test]
fn w2_store_deadline_mid_call() {
    unusable_store_stops(true);
}
