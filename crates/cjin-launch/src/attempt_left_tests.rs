// codechi:test zut
use super::*;
use cjin_cases::TestKind;
use cjin_runner::Ending;
use std::time::{Instant, UNIX_EPOCH};

fn case(id: &str) -> TestCase {
    TestCase { id: id.into(), runner: "cargo".into(), kind: TestKind::Pytest { node: id.into() } }
}

fn run() -> TestRun {
    TestRun {
        started: UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: UNIX_EPOCH, ended_monotonic: Instant::now(),
        evidence: Default::default(), build_records: Default::default(),
        outcome: "pass".into(), reason: None, why: String::new(), output: String::new(),
        duration_ms: None, file_duration_ms: None, rows: vec![], group: None, leftovers: vec![], input_gap: 0,
        untracked: Vec::new(), fault: None,
    }
}

fn partial(kept: Vec<Option<TestRun>>) -> Result<Vec<TestRun>, RunError> {
    Err(RunError { ending: Ending::Partial, kept, faults: vec![], started: true })
}

fn left_after(outcome: Result<Vec<TestRun>, RunError>) -> [Vec<String>; 3] {
    let cases = ["a", "b", "c"].map(case);
    let left = AttemptLeft::default();
    left.note(&cases.each_ref(), &outcome);
    cases.each_ref().map(|case| left.take(case))
}

fn ids(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| id.to_string()).collect()
}

#[test]
fn a_whole_run_leaves_no_test() {
    assert_eq!(left_after(Ok(vec![run(), run(), run()])), [ids(&[]), ids(&[]), ids(&[])]);
}

#[test]
fn a_short_run_leaves_the_cases_after_its_results() {
    assert_eq!(left_after(Ok(vec![run()])), [ids(&["b", "c"]), ids(&["c"]), ids(&["b"])]);
}

#[test]
fn a_partial_run_leaves_each_case_without_a_kept_result() {
    assert_eq!(left_after(partial(vec![None, Some(run())])), [ids(&["c"]), ids(&["a", "c"]), ids(&["a"])]);
}

#[test]
fn a_whole_retry_clears_what_the_first_attempt_left() {
    let cases = ["a", "b"].map(case);
    let left = AttemptLeft::default();
    left.note(&cases.each_ref(), &Ok(vec![]));
    left.note(&cases.each_ref(), &Ok(vec![run(), run()]));
    assert_eq!(cases.each_ref().map(|case| left.take(case)), [ids(&[]), ids(&[])]);
}

#[test]
fn a_retry_replaces_only_the_cases_it_ran() {
    let cases = ["a", "b"].map(case);
    let left = AttemptLeft::default();
    left.note(&cases.each_ref(), &Ok(vec![run()]));
    left.note(&[&cases[1]], &Ok(vec![run()]));
    assert_eq!(left.take(&cases[0]), ids(&["b"]));
    assert_eq!(left.take(&cases[1]), ids(&[]));
}
