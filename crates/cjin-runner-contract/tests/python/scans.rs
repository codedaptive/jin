// codechi:test rit
use super::*;

fn interrupted(body: &str, cause: &str) {
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        let test = format!("import os, sys\ndef test_one():\n    {body}\n    os._exit(0)");
        std::fs::write(ctx.evaluator.top().join("sample/test_a.py"), test).unwrap();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let case = TestCase::parse(ID, &ctx.config.runners[0]).unwrap();
        let runner = Pytest::new(ctx);
        assert_unknown(runner.run(&case), ID);
        assert_fault_note(&runner.notes(), ID, cause);
    });
}

#[test]
fn python_started_by_a_wrapper_reports_the_test_result() {
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        let top = ctx.evaluator.top();
        std::fs::write(top.join("sample/test_a.py"), "def test_one(): pass\n").unwrap();
        #[cfg(unix)]
        let wrapper = top.join("python-wrapper");
        #[cfg(windows)]
        let wrapper = top.join("python-wrapper.cmd");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::write(&wrapper, format!("#!/bin/sh\n\"{PYTHON}\" \"$@\"\n")).unwrap();
            std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        #[cfg(windows)]
        std::fs::write(&wrapper, format!("@\"{PYTHON}\" %*\r\n")).unwrap();
        let mut config = config("pytest");
        config.runners[0].program = Some(wrapper.to_string_lossy().into_owned());
        tracer_fake::settle(top, Some(ctx.state));
        let case = TestCase::parse(ID, &config.runners[0]).unwrap();
        let runner = Pytest::new(Execution { config: &config, ..ctx });
        let result = runner.run(&case);
        assert!(matches!(&result, Ok(run) if run.outcome == "pass"), "{result:?}");
    });
}

#[test]
fn missing_scans_leave_the_test_unknown_and_name_the_fault() {
    interrupted("pass", "cannot read pytest scans");
}

#[test]
fn truncated_scans_leave_the_test_unknown_and_name_the_fault() {
    let body = r#"from __main__ import destination, write_scans
    path = destination
    write_scans(path, probes=['/missing.py'])
    os.truncate(path, os.path.getsize(path) - 1)"#;
    interrupted(body, "incomplete pytest scans");
}

#[test]
fn successive_traces_receive_distinct_scan_arguments_outside_the_environment() {
    fixture("pytest", &[], |ctx| {
        let tracer = Fake::new([Traced::default(), Traced::default()]);
        let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
        let case = TestCase::parse(ID, &ctx.config.runners[0]).unwrap();
        for _ in 0..2 {
            assert_unknown(runner.run(&case), ID);
        }
        let calls = tracer.calls.lock().unwrap();
        assert_ne!(calls[0].args[1], calls[1].args[1]);
        for call in calls.iter() {
            let path = &call.args[1];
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
fn interrupted_pytest_leaves_the_test_unknown_and_names_the_stop() {
    fixture("pytest", &[], |ctx| {
        let why = "it passed its 30 s deadline";
        let tracer = Fake::new([Traced { why: why.into(), ..Default::default() }]);
        let case = TestCase::parse(ID, &ctx.config.runners[0]).unwrap();
        let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
        assert_unknown(runner.run(&case), ID);
        assert_fault_note(&runner.notes(), ID, why);
    });
}

#[test]
fn a_test_stopped_by_its_limit_is_its_own_error_and_a_file_run_is_retried_test_by_test() {
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        std::fs::write(ctx.evaluator.top().join("sample/test_a.py"), "def test_one(): pass\ndef test_two(): pass\n").unwrap();
        let stopped = || Traced {
            why: "it passed its 30 s deadline".into(), over_limit: Some(std::time::Instant::now()), ..Default::default()
        };
        let tracer = Fake::new([stopped(), stopped()]);
        let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
        let config = &ctx.config.runners[0];
        let case = TestCase::parse(ID, config).unwrap();
        let run = runner.run(&case).unwrap();
        assert_eq!(run.outcome, "error");
        assert!(run.why.contains("30 s limit on one test") && run.why.contains("slow"), "{}", run.why);
        let two = TestCase::parse("r:sample/test_a.py::test_two", config).unwrap();
        let error = runner.run_file(&[&case, &two]).unwrap_err();
        assert!(matches!(&error, RunError { ending: Ending::Unknown { message, .. }, .. } if message.contains("unknown test")), "{error:?}");
        let calls = tracer.calls.lock().unwrap();
        let limit = cjin_runner::test_deadline();
        let end = std::time::Duration::from_secs(5);
        assert_eq!((calls[0].limit, calls[1].limit), (limit, limit * 2 + end), "30 s for each test of a run, and 5 s to end it");
    });
}

#[test]
fn replaying_the_python_command_cannot_claim_its_parents_scans() {
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        let test = r#"import os, subprocess, sys
from __main__ import destination

def test_one():
    if 'REPLAY' not in os.environ:
        child = subprocess.run([sys.executable, *sys.orig_argv[1:]], env=dict(os.environ, REPLAY='1'), capture_output=True, text=True)
        assert child.returncode == 0, f"stdout:\n{child.stdout}\nstderr:\n{child.stderr}"
        assert not os.path.exists(destination)
"#;
        std::fs::write(ctx.evaluator.top().join("sample/test_a.py"), test).unwrap();
        passing(ctx, ID);
    });
}
