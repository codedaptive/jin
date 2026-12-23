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

fn unusable_store_goes_wide(mid_call: bool) {
    let (mut repo, test) = failing_repo();
    let stop = if mid_call {
        let stored = repo.store.observations_of(std::slice::from_ref(&test)).unwrap();
        let failure = stored.values().flatten().find(|obs| obs.outcome == "fail").unwrap();
        format!("answered fail py:a/test_two.py::test_two (result {})", failure.id)
    } else {
        "ran fail  0.01s py:a/test_two.py::test_two".to_string()
    };
    let reason = if mid_call { "store read deadline passed" } else { "the database was written by a newer Jin" };
    if mid_call {
        repo.unusable_at = Some(("groups_of", reason.into()));
    } else {
        repo.unusable = Some(reason.into());
    }
    let (report, proved) = repo.prove("zit", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?}; {}", report.text());
    assert!(ran(&report).contains(&test), "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    let token = format!("full set, store not used: {reason}");
    let text = report.text();
    assert!(text.contains(&token), "{text}");
    if let Some(size) = &report.size {
        assert!(size.contains(&token), "{text}");
    }
    assert_eq!(text.lines().last(), Some(stop.as_str()), "{text}");
    assert!(text.lines().rev().nth(1).is_some_and(|line| line.contains(&token) && line.ends_with("exit 1")), "{text}");
    assert!(repo.said.lock().unwrap().iter().any(|line| line.contains(reason)), "{text}");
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
fn receipt_read_latch_keeps_a_placement_fault() {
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
    assert!(proved.is_ok(), "{proved:?}; {}", report.text());
    assert!(report.wide_store, "{}", report.text());
    assert_eq!(report.exit, 4, "{}", report.text());
    assert!(report.faults.contains(&fault), "{}", report.text());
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
    assert!(repo.said.lock().unwrap().iter().any(|line| line.contains("store read deadline passed")));
    assert!(!report.wide_store, "{}", report.text());
    assert!(proved.is_ok(), "{proved:?}; {}", report.text());
    assert_eq!(report.exit, 4, "{}", report.text());
    assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{}", report.text());
}

#[test]
fn ting_not_ready_and_whole_store_unusable_report_both_reasons() {
    let (mut repo, test) = failing_repo();
    repo.ting_fails = Some((stand_ins::Question::Fresh, cjin_ting::TingError::NotReady(cjin_ting::NotReady::Silent(10))));
    repo.unusable = Some("the database was written by a newer Jin".into());
    let (report, proved) = repo.prove("zit", Some("a"), false, false);
    let text = report.text();
    assert!(proved.is_ok(), "{proved:?}; {text}");
    assert!(report.ran.iter().any(|run| run.case.id == test && run.outcome == "fail"), "{text}");
    assert_eq!(report.exit, 1, "{text}");
    let both = "full set, Ting not used: Ting did not answer within 10 s. full set, store not used: the database was written by a newer Jin";
    assert_eq!(text.lines().last(), Some("ran fail  0.01s py:a/test_two.py::test_two"), "{text}");
    assert!(text.lines().rev().nth(1).is_some_and(|line| line.contains(both) && line.ends_with("exit 1")), "{text}");
    let size = report.size.as_deref().expect("size line");
    assert!(size.contains(both), "{size}");
}

#[test]
fn failed_build_survives_a_failing_store_wide_restart() {
    let mut repo = Repo::new();
    repo.blobs.clear();
    repo.states.insert("a/test_unseen.py".into(), "unseen".into());
    repo.base.insert("a/test_unseen.py".into(), "unseen".into());
    repo.edit("a/src.py", "2");
    repo.unusable_at = Some(("receipt_for", "store read deadline passed".into()));
    repo.broken.push("1:py:a".into());
    repo.git_fails.insert("blobs", "restart cannot read blobs".into());
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(repo.said.lock().unwrap().iter().any(|line| line.contains("store read deadline passed")));
    assert!(repo.listed.lock().unwrap().iter().any(|source| source == "py:a"));
    assert!(proved.is_err(), "{proved:?}; {}", report.text());
    let error = proved.unwrap_err();
    assert!(error.starts_with("1:"), "{error}");
    assert!(error.contains("a does not compile"), "{error}");
    assert!(report.text().contains("restart cannot read blobs"), "{}", report.text());
    assert_eq!(report.faults.len(), 1, "{}", report.text());
}

#[test]
fn failed_build_met_again_by_the_store_wide_restart_is_no_fault() {
    let mut repo = Repo::new();
    repo.blobs.clear();
    repo.states.insert("a/test_unseen.py".into(), "unseen".into());
    repo.base.insert("a/test_unseen.py".into(), "unseen".into());
    repo.edit("a/src.py", "2");
    repo.unusable_at = Some(("receipt_for", "store read deadline passed".into()));
    repo.broken.push("1:py:a".into());
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    let error = proved.expect_err("a failed build ends the call");
    assert!(error.starts_with("1:"), "{error}");
    assert!(error.contains("a does not compile"), "{error}");
    assert!(report.faults.is_empty(), "{:?}; {}", report.faults, report.text());
}

#[test]
fn w1_whole_store_unusable() {
    unusable_store_goes_wide(false);
}

#[test]
fn w2_store_deadline_mid_call() {
    unusable_store_goes_wide(true);
}
