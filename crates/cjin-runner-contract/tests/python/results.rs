// codechi:test rit
//! The k12 review, list two: a pytest result is the asked test's own, never another id's or the summary's count, and
//! a failure pytest reported is kept though the rest of the run cannot be read.
use super::*;

const RENAMING: [(&str, &str); 2] = [
    ("sample/conftest.py", "import pytest\n\n@pytest.hookimpl(wrapper=True)\ndef pytest_runtest_makereport(item, call):\n    \
        report = yield\n    if item.name == 'test_two':\n        report.nodeid = report.nodeid.replace('test_two', 'test_renamed')\n    \
        return report\n"),
    ("sample/test_a.py", "def test_bad():\n    assert False, 'only_bad'\n\ndef test_two():\n    pass\n"),
];

#[test]
fn a_single_pytest_result_is_the_asked_tests_own_never_another_ids_or_a_count() {
    let files: Vec<&str> = RENAMING.iter().map(|(f, _)| *f).collect();
    fixture("pytest", &files, |ctx| {
        for (file, text) in RENAMING {
            std::fs::write(ctx.evaluator.top().join(file), text).unwrap();
        }
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let two = TestCase::parse("r:sample/test_a.py::test_two", &ctx.config.runners[0]).unwrap();
        match Pytest::new(ctx).run(&two) {
            Err(RunError { ending: Ending::Pending { message, .. }, .. }) => assert!(message.contains("test_renamed"), "{message}"),
            other => panic!("another id's result stood for test_two: {other:?}"),
        }
    });
}

#[test]
fn a_reported_pytest_failure_is_kept_beside_a_result_for_an_id_not_asked_for() {
    let files: Vec<&str> = RENAMING.iter().map(|(f, _)| *f).collect();
    fixture("pytest", &files, |ctx| {
        for (file, text) in RENAMING {
            std::fs::write(ctx.evaluator.top().join(file), text).unwrap();
        }
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let config = &ctx.config.runners[0];
        let bad = TestCase::parse("r:sample/test_a.py::test_bad", config).unwrap();
        let two = TestCase::parse("r:sample/test_a.py::test_two", config).unwrap();
        match Pytest::new(ctx).run_file(&[&bad, &two]) {
            Err(RunError { ending: Ending::Partial, kept, .. }) => {
                assert_eq!(kept[0].as_ref().map(|r| r.outcome.as_str()), Some("fail"), "{kept:?}");
                assert_eq!(kept[0].as_ref().map(|r| r.output.contains("\n\nJin: ")), Some(false), "{kept:?}");
                assert!(kept[1].is_none(), "{kept:?}");
            }
            other => panic!("the failure pytest reported was lost: {other:?}"),
        }
    });
}

fn check_xfail(mark: &str, body: &str, ini: bool, expected: &str) {
    let tracked: &[&str] = if ini { &["sample/test_a.py", "pytest.ini"] } else { &["sample/test_a.py"] };
    fixture("pytest", tracked, |ctx| {
        if ini {
            std::fs::write(ctx.evaluator.top().join("pytest.ini"), "[pytest]\nxfail_strict = true\n").unwrap();
        }
        std::fs::write(ctx.evaluator.top().join("sample/test_a.py"),
            format!("import pytest\n{mark}\ndef test_marked(): {body}\ndef test_pass(): pass\n")).unwrap();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let config = &ctx.config.runners[0];
        let marked = TestCase::parse("r:sample/test_a.py::test_marked", config).unwrap();
        let pass = TestCase::parse("r:sample/test_a.py::test_pass", config).unwrap();
        let runner = Pytest::new(ctx);
        let lone = runner.run(&marked).unwrap();
        let file = runner.run_file(&[&marked, &pass]).unwrap();
        assert_eq!(lone.outcome, expected, "{lone:?}");
        assert_eq!(file.iter().map(|r| r.outcome.as_str()).collect::<Vec<_>>(), [expected, "pass"]);
        for run in std::iter::once(&lone).chain(file.iter()) {
            assert_eq!(run.reason, Some(cjin_rows::Reason::Reported), "{run:?}");
            if run.outcome == "pass" || run.outcome == "skipped" {
                assert!(run.why.is_empty(), "{run:?}");
            }
        }
    });
}

#[test]
fn pytest_xfail_is_a_pass() {
    check_xfail("@pytest.mark.xfail", "assert False", false, "pass");
    check_xfail("@pytest.mark.xfail(reason='[NOTRUN] tracking')", "assert False", false, "pass");
}

#[test]
fn pytest_xfail_in_setup_is_a_skip() {
    let mut failures = 0;
    for mark in [
        "@pytest.fixture\ndef broken():\n    raise RuntimeError('setup')\n@pytest.mark.xfail\n@pytest.mark.usefixtures('broken')",
        "@pytest.fixture\ndef broken():\n    pytest.xfail('in setup')\n@pytest.mark.usefixtures('broken')",
        "@pytest.mark.xfail(run=False, reason='plain')",
    ] {
        if std::panic::catch_unwind(|| check_xfail(mark, "pass", false, "skipped")).is_err() {
            failures += 1;
        }
    }
    assert_eq!(failures, 0, "setup cases failed");
}

#[test]
fn pytest_xfail_with_teardown_xfail_is_one_pass() {
    let mark = "@pytest.fixture\ndef broken():\n    yield\n    raise RuntimeError('teardown')\n@pytest.mark.xfail\n@pytest.mark.usefixtures('broken')";
    let mut failures = 0;
    for body in ["assert False", "pass"] {
        if std::panic::catch_unwind(|| check_xfail(mark, body, false, "pass")).is_err() {
            failures += 1;
        }
    }
    assert_eq!(failures, 0, "teardown cases failed");
}

#[test]
fn pytest_xpass_is_a_pass() {
    check_xfail("@pytest.mark.xfail", "pass", false, "pass");
}

#[test]
fn pytest_strict_xpass_ini_is_a_fail() {
    check_xfail("@pytest.mark.xfail", "pass", true, "fail");
}

#[test]
fn pytest_strict_xpass_marker_is_a_fail() {
    check_xfail("@pytest.mark.xfail(strict=True)", "pass", false, "fail");
}

#[test]
fn pytest_notrun_is_a_skip() {
    check_xfail("@pytest.mark.xfail(run=False)", "assert False", false, "skipped");
}

#[test]
fn pytest_reports_skips_in_body_setup_and_collection() {
    let module = "import pytest\npytest.skip('off', allow_module_level=True)\ndef test_one(): pass\ndef test_two(): pass\n";
    for (source, names, expected) in [
        ("import pytest\ndef test_skip(): pytest.skip('why')\ndef test_pass(): pass\n", vec!["skip", "pass"], vec!["skipped", "pass"]),
        ("import pytest\n@pytest.mark.skip\ndef test_skip(): pass\ndef test_pass(): pass\n", vec!["skip", "pass"], vec!["skipped", "pass"]),
        (module, vec!["one", "two"], vec!["skipped", "skipped"]),
        (module, vec!["one"], vec!["skipped"]),
    ] {
        fixture("pytest", &["sample/test_a.py"], |ctx| {
            std::fs::write(ctx.evaluator.top().join("sample/test_a.py"), source).unwrap();
            tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
            let cases: Vec<_> = names.iter().map(|name| {
                TestCase::parse(&format!("r:sample/test_a.py::test_{name}"), &ctx.config.runners[0]).unwrap()
            }).collect();
            let runner = Pytest::new(ctx);
            let runs = match cases.as_slice() {
                [one] => runner.run(one).map(|run| vec![run]),
                _ => runner.run_file(&cases.iter().collect::<Vec<_>>()),
            }.unwrap_or_else(|e| panic!("{source} {names:?}: {e:?}"));
            assert_eq!(runs.iter().map(|r| r.outcome.as_str()).collect::<Vec<_>>(), expected, "{source} {names:?}");
            for run in runs {
                assert_eq!(run.reason, Some(cjin_rows::Reason::Reported), "{run:?}");
                assert!(run.why.is_empty(), "{run:?}");
            }
        });
    }
}
