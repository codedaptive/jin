// codechi:test rit
//! The k12 review, list two: a pytest result is the asked test's own, never another id's or the summary's count, and
//! a failure pytest reported is kept though the rest of the run cannot be read.
use super::*;

const RENAMING: [(&str, &str); 2] = [
    ("sample/conftest.py", "def pytest_collection_modifyitems(items):\n    for item in items:\n        if item.name == 'test_two':\n            \
        item._nodeid = item._nodeid.replace('test_two', 'test_renamed')\n"),
    ("sample/test_a.py", "def test_bad():\n    assert False, 'only_bad'\n\ndef test_two():\n    pass\n"),
];

#[test]
fn a_single_pytest_result_is_the_asked_tests_own_never_another_ids_or_a_count() {
    let files: Vec<&str> = RENAMING.iter().map(|(f, _)| *f).collect();
    fixture("pytest", &files, |ctx| {
        for (file, text) in RENAMING {
            std::fs::write(ctx.evaluator.top().join(file), text).unwrap();
        }
        let two = TestCase::parse("r:sample/test_a.py::test_two", &ctx.config.runners[0]).unwrap();
        match Pytest::new(ctx).run(&two) {
            Err(RunError::Pending { message, .. }) => assert!(message.contains("test_renamed"), "{message}"),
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
        let config = &ctx.config.runners[0];
        let bad = TestCase::parse("r:sample/test_a.py::test_bad", config).unwrap();
        let two = TestCase::parse("r:sample/test_a.py::test_two", config).unwrap();
        match Pytest::new(ctx).run_file(&[&bad, &two]) {
            Err(RunError::Partial(kept)) => {
                assert_eq!(kept[0].as_ref().map(|r| r.outcome.as_str()), Some("fail"), "{kept:?}");
                assert!(kept[1].is_none(), "{kept:?}");
            }
            other => panic!("the failure pytest reported was lost: {other:?}"),
        }
    });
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
                assert_eq!(run.reason, Some(cjin_runner::Reason::Reported), "{run:?}");
                assert!(run.why.is_empty(), "{run:?}");
            }
        });
    }
}
