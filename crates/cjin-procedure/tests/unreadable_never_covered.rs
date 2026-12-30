// codechi:test zit
mod stand_ins;

use cjin_rows::{Row, WT};
use cjin_store::{Observations, Receipts, Recorded, SavedRun};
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
    let observations = || repo.store.observations_of(std::slice::from_ref(&test)).unwrap()
        .into_values().map(|records| records.into_iter().map(|recorded| {
            let Recorded::Read(run) = recorded else { panic!("missing observations") };
            run
        }).collect::<Vec<_>>()).collect::<Vec<_>>();
    let before = observations().iter().flatten().count();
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
    assert_eq!(saved.iter().flatten().count(), before + 1);
    assert!(saved.iter().any(|runs| runs.last().is_some_and(|obs| obs.id == run.result_id)));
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
    let cause = if mid_call { "results not kept" } else { "nothing run" };
    assert_eq!(report.receipt_to_write, mid_call, "{}", report.text());
    assert_eq!(stand_ins::failed(proved), format!("4:store not ready, {cause}: {reason}\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"));
    assert!(report.ran.is_empty(), "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zit").unwrap().is_none());
}

fn save_first_receipt(repo: &mut Repo, left_out: Option<&str>) {
    let left = left_out.and_then(|test| repo.outcomes.remove_entry(test));
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    assert!(proved.is_ok(), "{proved:?}; {}", first.text());
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap();
    assert!(receipt.as_ref().is_some_and(|receipt| left_out.is_none_or(|test| !receipt.tests.iter().any(|held| held.test == test))), "{}", first.text());
    repo.outcomes.extend(left);
}

fn save_oldest_pass_reading_src(repo: &Repo, test: &str) {
    repo.store.save_run(&SavedRun {
        test, key: "src", rows: &[Row::new(WT, "a/src.py", &repo.states["a/src.py"])], duration_ms: Some(1), platform: "test",
        outcome: "pass", output: "", caller: "prove", reason: None, group: None,
    }, &[]).unwrap();
}

fn repo_with_unreadable_errors() -> (Repo, String) {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.reaches.clear();
    save_first_receipt(&mut repo, Some(&test));
    let rows = [Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])];
    for output in ["older error", "newer error"] {
        repo.store.save_run(&SavedRun {
            test: &test, key: "held", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "error", output,
            caller: "prove", reason: None, group: None,
        }, &[]).unwrap();
    }
    repo.unreadable_output = Some("output unavailable".into());
    (repo, test)
}

#[test]
fn prove_names_repeated_unreadable_output_once_and_picks_the_test() {
    let (mut repo, test) = repo_with_unreadable_errors();
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?}; {}", report.text());
    assert!(ran(&report).contains(&test), "{}", report.text());
    assert_eq!(report.findings.iter().filter(|line| line.as_str() ==
        "py:a/test_one.py::test_one: result Jin cannot read (output unavailable)").count(), 1, "{}", report.text());
}

#[test]
fn proven_names_each_unreadable_output_for_an_unsettled_test() {
    let (repo, _) = repo_with_unreadable_errors();
    let (report, proven) = repo.proven("zut", Some("a"));
    assert!(proven.is_ok(), "{proven:?}; {}", report.text());
    assert_eq!(report.findings.iter().filter(|line| line.as_str() ==
        "zone:a: a stored record cannot be read (output unavailable); it is missing, so zone:a is not proven.").count(), 2, "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.contains("result Jin cannot read (")), "{}", report.text());
}

#[test]
fn proven_names_a_missing_newest_keys_record_once_when_its_receipt_is_not_trusted() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.reaches.clear();
    save_first_receipt(&mut repo, Some(&test));
    let rows = [Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])];
    let newest = repo.store.save_run(&SavedRun {
        test: &test, key: "held", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "error", output: "newest error",
        caller: "prove", reason: None, group: None,
    }, &[]).unwrap();
    repo.damaged = vec![(newest, "unknown outcome".into())];
    let (report, proven) = repo.proven("zut", Some("a"));
    assert!(proven.is_ok(), "{proven:?}; {}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    let text = report.text();
    assert_eq!(report.findings.iter().filter(|line| *line ==
        "zone:a: a stored record cannot be read (unknown outcome); it is missing, so zone:a is not proven.").count(), 1, "{text}");
    assert!(!report.findings.iter().any(|line| line.contains("result Jin cannot read (")), "{text}");
    assert_eq!(text.matches("unknown outcome").count(), 1, "{text}");
    assert_eq!(text.lines().last(), Some("not proven: zone:a zut: py:a/test_one.py::test_one has a stored result Jin cannot read for the code now. prove --level zut proves it."), "{text}");
}

#[test]
fn proven_names_each_of_two_same_reason_damaged_records() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.reaches.clear();
    save_first_receipt(&mut repo, Some(&test));
    let rows = [Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])];
    for output in ["older error", "newer error"] {
        let saved = repo.store.save_run(&SavedRun {
            test: &test, key: "held", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "error", output,
            caller: "prove", reason: None, group: None,
        }, &[]).unwrap();
        repo.damaged.push((saved, "unknown outcome".into()));
    }
    let (report, proven) = repo.proven("zut", Some("a"));
    assert!(proven.is_ok(), "{proven:?}; {}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert_eq!(report.findings.iter().filter(|line| line.as_str() ==
        "zone:a: a stored record cannot be read (unknown outcome); it is missing, so zone:a is not proven.").count(), 2, "{}", report.text());
}

fn repo_whose_store_fails_grouping_a_damaged_record(outcome: &str) -> Repo {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.reaches.clear();
    save_first_receipt(&mut repo, (outcome != "pass").then_some(test.as_str()));
    let members = [Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])];
    let group = cjin_rows::group_row("startup:py", &members);
    let newest = repo.store.save_run(&SavedRun {
        test: &test, key: "held", rows: std::slice::from_ref(&group), duration_ms: Some(1), platform: "test",
        outcome, output: "newest output", caller: "prove", reason: None, group: Some((&group.name, &group.hash, &members)),
    }, &[]).unwrap();
    repo.damaged = vec![(newest, "unknown outcome".into())];
    repo.unusable_at = Some(("groups_of", "disk I/O error".into()));
    repo
}

#[test]
fn prove_names_no_unreadable_result_when_grouping_fails() {
    for (read_in, outcome) in [("decide", "error"), ("level", "pass")] {
        let mut repo = repo_whose_store_fails_grouping_a_damaged_record(outcome);
        repo.edit("a/src.py", "2");
        let (report, result) = repo.prove("zut", Some("a"), false, false);
        assert_eq!(stand_ins::failed(result), "4:store not ready, nothing run: disk I/O error\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first", "{read_in}: {}", report.text());
        assert_eq!(report.exit, 4, "{read_in}: {}", report.text());
        assert_eq!(report.faults.iter().map(|fault| fault.reason.as_str()).collect::<Vec<_>>(), ["store-not-ready"], "{read_in}: {}", report.text());
        assert!(report.ran.is_empty(), "{read_in}: {}", report.text());
        assert!(!report.findings.iter().any(|line| line.contains("result Jin cannot read (") || line.contains("disk I/O error")), "{read_in}: {}", report.text());
    }
}

#[test]
fn proven_names_no_missing_record_when_grouping_fails() {
    let repo = repo_whose_store_fails_grouping_a_damaged_record("error");
    let (report, result) = repo.proven("zut", Some("a"));
    assert_eq!(stand_ins::failed(result), "4:store not ready, nothing run: disk I/O error\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first", "{}", report.text());
    assert_eq!(report.exit, 4, "{}", report.text());
    assert_eq!(report.faults.iter().map(|fault| fault.reason.as_str()).collect::<Vec<_>>(), ["store-not-ready"], "{}", report.text());
    assert!(report.stop_line.is_none() && report.findings.is_empty(), "{}", report.text());
}

#[test]
fn holding_keys_are_judged_in_record_time_order() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|name, _| name == &test);
    repo.reaches.clear();
    let rows = [Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])];
    for (key, outcome, output) in [("b", "fail", "older failure"), ("a", "fail", "newest failure")] {
        repo.store.save_run(&SavedRun {
            test: &test, key, rows: &rows, duration_ms: Some(1), platform: "test", outcome, output,
            caller: "prove", reason: None, group: None,
        }, &[]).unwrap();
    }
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?}; {}", report.text());
    assert!(!ran(&report).contains(&test), "{}", report.text());
    assert!(report.answered.iter().any(|(case, answer)| case.id == test
        && answer.outcome == "fail" && answer.message == "newest failure"), "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
}

#[test]
fn a_missing_key_with_a_newer_readable_failure_answers() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|name, _| name == &test);
    repo.reaches.clear();
    let rows = [Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])];
    let older = repo.store.save_run(&SavedRun {
        test: &test, key: "held", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "error", output: "older damaged",
        caller: "prove", reason: None, group: None,
    }, &[]).unwrap();
    repo.store.save_run(&SavedRun {
        test: &test, key: "held", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "fail", output: "newer failure",
        caller: "prove", reason: None, group: None,
    }, &[]).unwrap();
    repo.damaged = vec![(older, "unknown outcome".into())];
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?}; {}", report.text());
    assert!(!ran(&report).contains(&test), "{}", report.text());
    assert!(report.answered.iter().any(|(case, answer)| case.id == test
        && answer.outcome == "fail" && answer.message == "newer failure"), "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
}

#[test]
fn a_missing_key_whose_newest_record_is_unreadable_is_run() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|name, _| name == &test);
    repo.reaches.clear();
    let rows = [Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])];
    repo.store.save_run(&SavedRun {
        test: &test, key: "held", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "fail", output: "older failure",
        caller: "prove", reason: None, group: None,
    }, &[]).unwrap();
    let newer = repo.store.save_run(&SavedRun {
        test: &test, key: "held", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "error", output: "newer damaged",
        caller: "prove", reason: None, group: None,
    }, &[]).unwrap();
    repo.damaged = vec![(newer, "unknown outcome".into())];
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?}; {}", report.text());
    assert!(ran(&report).contains(&test), "{}", report.text());
    assert!(!report.answered.iter().any(|(case, _)| case.id == test), "{}", report.text());
}

#[test]
fn pass_over_an_unreadable_older_record_answers_and_names_nothing() {
    for (label, damaged) in [("unreadable output", false), ("damaged record", true)] {
        let mut repo = Repo::new();
        let test = id("a/test_one.py");
        repo.outcomes.retain(|name, _| name == &test);
        repo.reaches.clear();
        save_oldest_pass_reading_src(&repo, &test);
        let rows = [Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])];
        let older = repo.store.save_run(&SavedRun {
            test: &test, key: "held", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "error", output: "older error",
            caller: "prove", reason: None, group: None,
        }, &[]).unwrap();
        repo.store.save_run(&SavedRun {
            test: &test, key: "held", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "pass", output: "",
            caller: "prove", reason: None, group: None,
        }, &[]).unwrap();
        if damaged {
            repo.damaged = vec![(older, "unknown outcome".into())];
        } else {
            repo.reads_window.unreadable_outputs.insert(older, "output unavailable".into());
        }
        repo.edit("a/src.py", "2");
        let (report, proved) = repo.prove("zut", Some("a"), false, false);
        assert!(proved.is_ok(), "{label}: {proved:?}; {}", report.text());
        assert!(!ran(&report).contains(&test), "{label}: {}", report.text());
        assert!(report.answered.iter().any(|(case, answer)| case.id == test && answer.outcome == "pass"), "{label}: {}", report.text());
        assert!(!report.findings.iter().any(|line| line.contains("result Jin cannot read")), "{label}: {}", report.text());
    }
}

#[test]
fn an_older_keys_unreadable_record_does_not_block_the_newest_keys_pass() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|name, _| name == &test);
    repo.reaches.clear();
    save_oldest_pass_reading_src(&repo, &test);
    let rows = [Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])];
    let damaged = repo.store.save_run(&SavedRun {
        test: &test, key: "a", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "error", output: "older error",
        caller: "prove", reason: None, group: None,
    }, &[]).unwrap();
    repo.store.save_run(&SavedRun {
        test: &test, key: "b", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "pass", output: "",
        caller: "prove", reason: None, group: None,
    }, &[]).unwrap();
    repo.damaged = vec![(damaged, "unknown outcome".into())];
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?}; {}", report.text());
    assert!(!ran(&report).contains(&test), "{}", report.text());
    assert!(report.answered.iter().any(|(case, answer)| case.id == test && answer.outcome == "pass"), "{}", report.text());
    assert_eq!(report.findings.iter().filter(|line| *line == "py:a/test_one.py::test_one: result Jin cannot read (unknown outcome)").count(), 1, "{}", report.text());
}

#[test]
fn an_answered_test_names_an_unreadable_record_of_a_key_that_does_not_hold() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|name, _| name == &test);
    repo.reaches.clear();
    let stale_rows = [Row::new(WT, "a/src.py", &repo.states["a/src.py"])];
    let held_rows = [Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])];
    let damaged = repo.store.save_run(&SavedRun {
        test: &test, key: "stale", rows: &stale_rows, duration_ms: Some(1), platform: "test", outcome: "error", output: "older error",
        caller: "prove", reason: None, group: None,
    }, &[]).unwrap();
    repo.store.save_run(&SavedRun {
        test: &test, key: "held", rows: &held_rows, duration_ms: Some(1), platform: "test", outcome: "pass", output: "",
        caller: "prove", reason: None, group: None,
    }, &[]).unwrap();
    repo.damaged = vec![(damaged, "unknown outcome".into())];
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?}; {}", report.text());
    assert!(!ran(&report).contains(&test), "{}", report.text());
    assert!(report.answered.iter().any(|(case, answer)| case.id == test && answer.outcome == "pass"), "{}", report.text());
    assert_eq!(report.findings.iter().filter(|line| *line == "py:a/test_one.py::test_one: result Jin cannot read (unknown outcome)").count(), 1, "{}", report.text());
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
    repo.file_of_error = Some(cjin_runner::RunFault::Failed(fault.error("cannot locate test file")));
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(stand_ins::failed(proved), "4:store not ready, nothing run: store read deadline passed\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first");
    assert!(report.ran.is_empty(), "{}", report.text());
}

#[test]
fn bound_after_unusable_receipt_does_not_restart_wide() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.unusable_at = Some(("receipt_for", "store read deadline passed".into()));
    repo.placement_error = Some(stand_ins::ting_cut());
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(stand_ins::failed(proved), "4:store not ready, nothing run: store read deadline passed\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first");
    assert!(report.ran.is_empty(), "{}", report.text());
}

#[test]
fn ting_not_ready_and_whole_store_unusable_stop_without_running() {
    let (mut repo, _) = failing_repo();
    repo.ting_fails = Some((stand_ins::Question::Fresh, cjin_ting::TingError::NotReady(cjin_ting::NotReady::Silent(10))));
    repo.unusable = Some("the database was written by a newer Jin".into());
    let (report, proved) = repo.prove("zit", Some("a"), false, false);
    let error = stand_ins::failed(proved);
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

#[test]
fn prove_names_unreadable_registration_with_a_readable_result_once() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|name, _| name == &test);
    repo.reaches.clear();
    let rows = [Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])];
    repo.store.save_run(&SavedRun {
        test: &test, key: "held", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "pass", output: "",
        caller: "prove", reason: None, group: None,
    }, &[]).unwrap();
    repo.newest_unusable.push(test.clone());
    repo.reads_window.registration_reasons.insert(test.clone(), "unreadable inputs".into());
    repo.edit("a/test_one.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?}; {}", report.text());
    assert!(ran(&report).contains(&test), "{}", report.text());
    assert_eq!(report.findings.iter().filter(|line| line.as_str() ==
        "py:a/test_one.py::test_one: result Jin cannot read (unreadable inputs)").count(), 1, "{}", report.text());
}

#[test]
fn newest_unusable_with_holding_rows_runs_instead_of_answering_pass() {
    let test = id("a/test_one.py");
    for (unusable, runs, answered) in [(false, false, true), (true, true, false)] {
        let mut repo = Repo::new();
        repo.outcomes.retain(|name, _| name == &test);
        repo.edit("a/test_one.py", "2");
        let rows = [Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"]), Row::new(WT, "a/src.py", &repo.states["a/src.py"])];
        repo.store.save_run(&SavedRun {
            test: &test, key: "held", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "pass", output: "",
            caller: "prove", reason: None, group: None,
        }, &[]).unwrap();
        if unusable {
            repo.newest_unusable_with_rows.push(test.clone());
        }
        let (report, proved) = repo.prove("zut", Some("a"), false, false);
        assert!(proved.is_ok(), "unusable={unusable}: {proved:?}; {}", report.text());
        assert_eq!(ran(&report).contains(&test), runs, "unusable={unusable}: {}", report.text());
        assert_eq!(report.answered.iter().any(|(case, _)| case.id == test), answered, "unusable={unusable}: {}", report.text());
    }
}
