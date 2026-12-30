// codechi:test rit
//! Each runner must account for all requested names, even on a mixed verdict, and each result covers the file the
//! passing test uses: read while it ran, or, for a runner that runs untraced, among what it is built from.
use super::*;

pub(super) fn check_group(runner: &dyn Runner, config: &RunnerConfig, good: &str, bad: &str) {
    let good = TestCase::parse(good, config).unwrap();
    let bad = TestCase::parse(bad, config).unwrap();
    let runs = runner.run_file(&[&bad, &good]).unwrap();
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0].outcome, "fail");
    assert!(runs[0].output.contains("only_bad"), "{}", runs[0].output);
    assert_passed(&runs[1]);
    assert!(!runs[1].output.contains("only_bad"));
    assert_eq!(runs[0].rows, runs[1].rows);
    assert_eq!(runs[0].group, runs[1].group);
    let covered: Vec<&Row> = runs[1].rows.iter().chain(runs[1].group.iter().flat_map(|(_, _, members)| members)).collect();
    assert!(covered.iter().any(|r| std::path::Path::new(&r.name).ends_with("input") && r.kind == cjin_rows::WT), "{covered:?}");
}

#[test]
fn python_retains_both_verdicts_and_the_runtime_union() {
    fixture("pytest", &["sample/test_a.py", "input"], |ctx| {
        let top = ctx.evaluator.top();
        std::fs::write(top.join("input"), "ok").unwrap();
        std::fs::write(top.join("sample/test_a.py"), r#"
def test_one(): assert open('input').read() == 'ok'
def test_bad(): assert False, 'only_bad'
"#).unwrap();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        check_group(&cjin_runner_pytest::Pytest::new(ctx), &ctx.config.runners[0], python::ID, "r:sample/test_a.py::test_bad");
    });
}

#[test]
fn fake_keeps_group_results_in_request_order() {
    let config = config("pytest");
    let good = python::ID;
    let bad = "r:sample/test_a.py::test_bad";
    let clock = std::time::Instant::now();
    let run = TestRun {
        build_records: Default::default(),
        started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
        ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: clock,
        evidence: Default::default(),
        reason: None, input_gap: 1, leftovers: vec![], outcome: "pass".into(),
        why: String::new(), output: String::new(), duration_ms: Some(1), file_duration_ms: None,
        rows: vec![Row::new(cjin_rows::WT, "input", "hi")], group: None,
        untracked: Vec::new(), fault: None,
    };
    let failed = TestRun { rows: vec![], outcome: "fail".into(), output: "only_bad".into(), ..run.clone() };
    let fake = runner_fake::Fake { results: [(good.into(), Ok(run)), (bad.into(), Ok(failed))].into(), permit: Some(std::sync::Arc::new(cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed))), ..Default::default() };
    check_group(&fake, &config.runners[0], good, bad);
}

#[test]
fn python_keeps_a_reported_failure_when_the_run_ends_early() {
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        let top = ctx.evaluator.top();
        std::fs::write(top.join("sample/test_a.py"), r#"
import os
def test_bad(): assert False, 'only_bad'
def test_gone(): os._exit(3)
"#).unwrap();
        tracer_fake::settle(top, Some(ctx.state));
        let config = &ctx.config.runners[0];
        let bad = TestCase::parse("r:sample/test_a.py::test_bad", config).unwrap();
        let gone = TestCase::parse("r:sample/test_a.py::test_gone", config).unwrap();
        match cjin_runner_pytest::Pytest::new(ctx).run_file(&[&bad, &gone]) {
            Err(RunError { ending: Ending::Partial, kept, .. }) => {
                assert_eq!(kept[0].as_ref().map(|r| r.outcome.as_str()), Some("fail"), "{kept:?}");
                assert!(kept[0].as_ref().is_some_and(|r| r.output.contains("only_bad")), "{kept:?}");
                assert!(kept[1].is_none(), "{kept:?}");
            }
            other => panic!("the failure pytest reported was lost: {other:?}"),
        }
    });
}

#[test]
fn python_keeps_a_single_test_failure_when_the_run_ends_early() {
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        let top = ctx.evaluator.top();
        std::fs::write(top.join("sample/test_a.py"), r#"
import os
import pytest

@pytest.fixture
def ends():
    yield
    os._exit(3)

def test_bad(ends): assert False, 'only_bad'
"#).unwrap();
        tracer_fake::settle(top, Some(ctx.state));
        let config = &ctx.config.runners[0];
        let bad = TestCase::parse("r:sample/test_a.py::test_bad", config).unwrap();
        match cjin_runner_pytest::Pytest::new(ctx).run_file(&[&bad]) {
            Err(RunError { ending: Ending::Partial, kept, .. }) => {
                assert_eq!(kept[0].as_ref().map(|r| r.outcome.as_str()), Some("fail"), "{kept:?}");
            }
            Ok(runs) if runs.len() == 1 && runs[0].outcome == "fail" => {}
            other => panic!("the failure pytest reported was lost: {other:?}"),
        }
    });
}
