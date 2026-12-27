// codechi:test rit
//! The k13 review, list two: an assertion failure survives a teardown error, and a failure kept from a run whose
//! scans are incomplete keeps what the tracer saw it read.
use super::*;

const TEARDOWN: &str = "import pytest\n\n@pytest.fixture\ndef broken():\n    yield\n    raise RuntimeError('teardown_broke')\n\n\
    def test_bad(broken):\n    assert False, 'only_bad'\n\ndef test_good():\n    pass\n";

fn assert_failed(run: &TestRun) {
    assert_eq!(run.outcome, "fail", "a failed assertion became {}: {}\n{}", run.outcome, run.why, run.output);
    assert!(run.output.contains("only_bad") && run.output.contains("teardown_broke"), "{}", run.output);
}

#[test]
fn an_assertion_that_fails_before_a_teardown_error_is_a_failure() {
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        std::fs::write(ctx.evaluator.top().join("sample/test_a.py"), TEARDOWN).unwrap();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let config = &ctx.config.runners[0];
        let bad = TestCase::parse("r:sample/test_a.py::test_bad", config).unwrap();
        let good = TestCase::parse("r:sample/test_a.py::test_good", config).unwrap();
        assert_failed(&Pytest::new(ctx).run(&bad).unwrap());
        let runs = Pytest::new(ctx).run_file(&[&bad, &good]).unwrap();
        assert_failed(&runs[0]);
        assert_passed(&runs[1]);
    });
}

#[test]
fn an_assertion_that_fails_before_a_teardown_error_stays_a_failure_when_the_run_ends_early() {
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        let text = TEARDOWN.replace("    pass\n", "    import os\n    os._exit(0)\n");
        std::fs::write(ctx.evaluator.top().join("sample/test_a.py"), text).unwrap();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let config = &ctx.config.runners[0];
        let bad = TestCase::parse("r:sample/test_a.py::test_bad", config).unwrap();
        let good = TestCase::parse("r:sample/test_a.py::test_good", config).unwrap();
        match Pytest::new(ctx).run_file(&[&bad, &good]) {
            Err(RunError { ending: Ending::Partial, kept, .. }) => {
                assert_failed(kept[0].as_ref().expect("the reported failure was lost"));
                assert!(kept[1].is_none(), "{kept:?}");
            }
            other => panic!("the failure pytest reported was lost: {other:?}"),
        }
    });
}

#[test]
fn a_failure_kept_from_incomplete_scans_keeps_what_the_tracer_saw_it_read() {
    let files = ["sample/test_a.py", "sample/data.txt"];
    fixture("pytest", &files, |ctx| {
        let top = ctx.evaluator.top();
        std::fs::write(top.join(files[1]), "input\n").unwrap();
        let test = "import os\n\ndef test_bad():\n    assert open('sample/data.txt').read() == 'other', 'only_bad'\n\n\
            def test_exit():\n    os._exit(0)\n";
        std::fs::write(top.join(files[0]), test).unwrap();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let config = &ctx.config.runners[0];
        let bad = TestCase::parse("r:sample/test_a.py::test_bad", config).unwrap();
        let exit = TestCase::parse("r:sample/test_a.py::test_exit", config).unwrap();
        let data = ctx.evaluator.now(cjin_rows::WT, files[1]);
        match Pytest::new(ctx).run_file(&[&bad, &exit]) {
            Err(RunError { ending: Ending::Partial, kept, .. }) => {
                let failure = kept[0].as_ref().expect("the reported failure was lost");
                assert_eq!(failure.outcome, "fail", "{failure:?}");
                assert!(failure.rows.contains(&data), "the failure kept none of what it read: {:?}", failure.rows);
                assert!(failure.output.contains("only_bad") && failure.output.contains("cannot read pytest scans"), "{}", failure.output);
                assert!(kept[1].is_none(), "{kept:?}");
            }
            other => panic!("the failure pytest reported was lost: {other:?}"),
        }
    });
}
