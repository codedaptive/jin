// codechi:test zut
//! The limit on one test's own time (ruling 52) never takes a failure the tool reported (ruling 73, the k12 review): a
//! slow test that passed is its error, a slow test that failed stays failed.
use cjin_runner::{past_limit, TestRun};

fn ended(outcome: &str) -> TestRun {
    TestRun {
        leftovers: Vec::new(), input_gap: 0, outcome: outcome.into(), why: String::new(), output: "only_bad".into(),
        duration_ms: 45_000, rows: Vec::new(), group: None,
    }
}

#[test]
fn a_slow_test_that_failed_stays_failed_and_one_that_passed_is_its_error() {
    let mut failed = ended("fail");
    past_limit(&mut failed, 45_000);
    assert_eq!((failed.outcome.as_str(), failed.output.as_str()), ("fail", "only_bad"), "the limit took the reported failure: {failed:?}");
    let mut passed = ended("pass");
    past_limit(&mut passed, 45_000);
    assert_eq!(passed.outcome, "error");
    assert!(passed.why.contains("30 s limit on one test"), "{}", passed.why);
}
