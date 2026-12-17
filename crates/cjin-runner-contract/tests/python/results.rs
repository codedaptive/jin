// codechi:test rit
//! The k12 review, list two: a pytest result is the asked test's own, never another id's or the summary's count, and
//! a failure pytest reported is kept though the rest of the run cannot be read.
use super::*;

/// A test file whose `test_two` pytest reports under another id (`test_renamed`), as a plugin that rewrites ids does.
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
        match Pytest(ctx).run(&two) {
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
        match Pytest(ctx).run_file(&[&bad, &two]) {
            Err(RunError::Partial(kept)) => {
                assert_eq!(kept[0].as_ref().map(|r| r.outcome.as_str()), Some("fail"), "{kept:?}");
                assert!(kept[1].is_none(), "{kept:?}");
            }
            other => panic!("the failure pytest reported was lost: {other:?}"),
        }
    });
}
