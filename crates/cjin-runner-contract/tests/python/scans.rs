// codechi:test rit
use super::*;

fn interrupted(body: &str) -> String {
    let _line = LINE.lock().unwrap_or_else(|e| e.into_inner());
    let mut line = None;
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        let test = format!("import os, sys\ndef test_one():\n    {body}\n    os._exit(0)");
        std::fs::write(ctx.evaluator.top().join("sample/test_a.py"), test).unwrap();
        let case = TestCase::parse(ID, &ctx.config.runners[0]).unwrap();
        let error = Pytest::new(ctx).run(&case).unwrap_err();
        line = cjin_runner::take_tracer_fault_line();
        assert!(matches!(&error, RunError::Unknown { message, .. } if message.contains(ID)), "{error:?}");
    });
    let line = line.unwrap();
    assert!(line.contains(ID), "{line}");
    line
}

#[test]
fn missing_scans_are_a_tracer_fault() {
    assert!(interrupted("pass").contains("cannot read pytest scans"));
}

#[test]
fn truncated_scans_are_a_tracer_fault() {
    let body = r#"from __main__ import write_scans
    path = sys.orig_argv[3]
    write_scans(path, probes=['/missing.py'])
    os.truncate(path, os.path.getsize(path) - 1)"#;
    assert!(interrupted(body).contains("incomplete pytest scans"));
}

#[test]
fn successive_traces_receive_distinct_scan_arguments_outside_the_environment() {
    let _line = LINE.lock().unwrap_or_else(|e| e.into_inner());
    fixture("pytest", &[], |ctx| {
        let tracer = Fake::new([Traced::default(), Traced::default()]);
        let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
        let case = TestCase::parse(ID, &ctx.config.runners[0]).unwrap();
        for _ in 0..2 {
            let result = runner.run(&case);
            assert!(matches!(&result, Err(RunError::Unknown { message, .. }) if message.contains(ID)), "{result:?}");
            let line = cjin_runner::take_tracer_fault_line().unwrap();
            assert!(line.contains(ID) && line.contains("cannot read pytest scans"), "{line}");
        }
        let calls = tracer.calls.lock().unwrap();
        assert_ne!(calls[0].args[2], calls[1].args[2]);
        for call in calls.iter() {
            let path = &call.args[2];
            assert_eq!(std::path::Path::new(path).parent(), Some(ctx.state));
            assert!(call.keep.is_empty());
            assert!(call.env.iter().all(|(_, value)| !value.contains(path)));
        }
    });
}

#[cfg(unix)]
#[test]
fn forked_python_cannot_publish_the_parent_scan_record() {
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        let test = r#"import os
from __main__ import destination, write_scans

def test_one():
    pid = os.fork()
    if not pid:
        write_scans(destination)
        os._exit(0)
    assert os.waitpid(pid, 0)[1] == 0
    assert not os.path.exists(destination)
"#;
        std::fs::write(ctx.evaluator.top().join("sample/test_a.py"), test).unwrap();
        passing(ctx, ID);
    });
}

#[test]
fn interrupted_pytest_names_the_stop_and_keeps_the_trace_unproven() {
    let _line = LINE.lock().unwrap_or_else(|e| e.into_inner());
    fixture("pytest", &[], |ctx| {
        let why = "it passed its 30 s deadline";
        let tracer = Fake::new([Traced { why: why.into(), ..Default::default() }]);
        let case = TestCase::parse(ID, &ctx.config.runners[0]).unwrap();
        let error = Pytest::new(Execution { tracer: &tracer, ..ctx }).run(&case).unwrap_err();
        assert!(matches!(&error, RunError::Unknown { message, .. } if message.contains(ID)), "{error:?}");
        let line = cjin_runner::take_tracer_fault_line().unwrap();
        assert!(line.contains(ID) && line.contains(why) && line.contains("cannot read pytest scans"), "{line}");
    });
}

#[test]
fn a_test_stopped_by_its_limit_is_its_own_error_and_a_file_run_is_retried_test_by_test() {
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        std::fs::write(ctx.evaluator.top().join("sample/test_a.py"), "def test_one(): pass\ndef test_two(): pass\n").unwrap();
        let stopped = || Traced { why: "it passed its 30 s deadline".into(), over_limit: true, ..Default::default() };
        let tracer = Fake::new([stopped(), stopped()]);
        let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
        let config = &ctx.config.runners[0];
        let case = TestCase::parse(ID, config).unwrap();
        let run = runner.run(&case).unwrap();
        assert_eq!(run.outcome, "error");
        assert!(run.why.contains("30 s limit on one test") && run.why.contains("slow"), "{}", run.why);
        let two = TestCase::parse("r:sample/test_a.py::test_two", config).unwrap();
        let error = runner.run_file(&[&case, &two]).unwrap_err();
        assert!(matches!(&error, RunError::Unknown { message, .. } if message.contains("unknown test")), "{error:?}");
        let calls = tracer.calls.lock().unwrap();
        let limit = cjin_runner::TEST_DEADLINE;
        let end = std::time::Duration::from_secs(5);
        assert_eq!((calls[0].limit, calls[1].limit), (limit, limit * 2 + end), "30 s for each test of a run, and 5 s to end it");
    });
}

#[test]
fn a_test_past_its_own_limit_is_its_error_though_its_files_run_finished() {
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        let test = "import _pytest.timing as timing\n\ndef test_one():\n    real = timing.perf_counter\n    \
            timing.perf_counter = lambda: real() + 45.0\n\ndef test_two():\n    pass\n";
        std::fs::write(ctx.evaluator.top().join("sample/test_a.py"), test).unwrap();
        let config = &ctx.config.runners[0];
        let one = TestCase::parse(ID, config).unwrap();
        let two = TestCase::parse("r:sample/test_a.py::test_two", config).unwrap();
        let runs = Pytest::new(ctx).run_file(&[&one, &two]).unwrap();
        assert!(runs[0].duration_ms >= 45_000, "pytest's clock did not move: {} ms", runs[0].duration_ms);
        assert_eq!(runs[0].outcome, "error", "a test that took 45 s of a 60 s file run passed: {} ms", runs[0].duration_ms);
        assert!(runs[0].why.contains("30 s limit on one test") && runs[0].why.contains("slow"), "{}", runs[0].why);
        assert_passed(&runs[1]);
    });
}

#[test]
fn replaying_the_python_command_cannot_claim_its_parents_scans() {
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        let test = r#"import os, subprocess, sys
from __main__ import destination

def test_one():
    if 'REPLAY' not in os.environ:
        subprocess.run(sys.orig_argv, env=dict(os.environ, REPLAY='1'), check=True)
        assert not os.path.exists(destination)
"#;
        std::fs::write(ctx.evaluator.top().join("sample/test_a.py"), test).unwrap();
        passing(ctx, ID);
    });
}
