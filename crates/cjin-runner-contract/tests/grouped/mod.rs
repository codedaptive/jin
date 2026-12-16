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
        check_group(&cjin_runner_pytest::Pytest(ctx), &ctx.config.runners[0], python::ID, "r:sample/test_a.py::test_bad");
    });
}

#[test]
fn fake_keeps_group_results_in_request_order() {
    let config = config("pytest");
    let good = python::ID;
    let bad = "r:sample/test_a.py::test_bad";
    let run = TestRun {
        input_gap: 1, leftovers: vec![], outcome: "pass".into(),
        why: String::new(), output: String::new(), duration_ms: 1,
        rows: vec![Row::new(cjin_rows::WT, "input", "hi")], group: None,
    };
    let failed = TestRun { rows: vec![], outcome: "fail".into(), output: "only_bad".into(), ..run.clone() };
    let fake = runner_fake::Fake { results: [(good.into(), Ok(run)), (bad.into(), Ok(failed))].into(), ..Default::default() };
    check_group(&fake, &config.runners[0], good, bad);
}
