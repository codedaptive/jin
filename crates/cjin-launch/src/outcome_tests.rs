// codechi:test zut
use crate::outcome::Left;
use cjin_cases::{TestCase, TestKind, ToolFault};
use cjin_report::Report;
use cjin_rows::Reason;
use cjin_runner::{told_to_stop, Allowance, ChecksPassed, Ending, RunError, StopKind, TestRun, Unbounded, Unkept};
use crate::Latch;
use store_memory::Memory;

#[test]
fn take_preserves_the_worker_moment_of_a_left_out_read_through_a_stop() {
    let case = TestCase { id: "p:t".into(), runner: "p".into(), kind: TestKind::Pytest { node: "t".into() } };
    let mut left = Left::default();
    let mut report = Report::default();
    let met = std::time::Instant::now() - std::time::Duration::from_secs(1);
    let attempt = Some(Err(RunError::from(Ending::LeftOut("left/out.rs".into(), met))));
    left.stop.record(StopKind::Bound, Some("bound"));
    let result = left.take(&Memory::default(), &case, &[], attempt, &mut report,
        (&Latch::default(), &Allowance::new(&Unbounded, &ChecksPassed)));
    assert_eq!(result, Ok(None));
    assert_eq!(left.stop.kind(), Some(StopKind::Bound));
    assert_eq!(left.read_left_out, vec![(case, "left/out.rs".into(), met)]);
}

#[test]
fn take_keeps_the_first_failed_build_and_reports_later_ones_without_ending_publication() {
    let mut left = Left::default();
    let mut report = Report::default();
    let db = Memory::default();
    let latch = Latch::default();
    for (id, text) in [("p:a", "1:first"), ("p:b", "1:second")] {
        let case = TestCase { id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() } };
        let attempt = Some(Err(RunError::from(Ending::Fatal(text.into()))));
        assert_eq!(left.take(&db, &case, &[], attempt, &mut report, (&latch, &Allowance::new(&Unbounded, &ChecksPassed))), Ok(None));
        assert!(left.result.is_ok());
        assert_eq!(left.build_failed.as_deref(), Some("1:first"));
    }
    assert_eq!(report.pending.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(), ["p:a", "p:b"]);
    assert_eq!(report.findings, ["second"]);
}

fn take_pending_records_recognized_tool_faults(fault: &str, expected: Vec<ToolFault>) {
    let case = TestCase { id: "p:t".into(), runner: "p".into(), kind: TestKind::Pytest { node: "t".into() } };
    let mut report = Report::default();
    let mut left = Left::default();
    let db = Memory::default();
    let latch = Latch::default();
    let error = RunError::from(Ending::Pending {
        message: "not run".into(), fault: Some(fault.into()), tracer_fault: false,
        unkept: None, retry_on_change: None, reads: Vec::new(),
    });
    let result = left.take(&db, &case, &[], Some(Err(error)), &mut report, (&latch, &Allowance::new(&Unbounded, &ChecksPassed)));
    assert_eq!(result, Ok(None));
    assert!(left.result.is_ok());
    assert_eq!(report.pending.len(), 1);
    assert_eq!(report.pending[0].0.id, "p:t");
    assert_eq!(report.faults, expected, "{fault}");
}

macro_rules! pending_fault_cases {
    ($( $name:ident: ($fault:expr, $expected:expr) ),+ $(,)?) => {
        $(#[test] fn $name() { take_pending_records_recognized_tool_faults($fault, $expected); })+
    };
}

pending_fault_cases! {
    pending_build_output_missing: (
        "4:missing program in build folder\ntool fault: build-output-missing; slower path: the same command, which builds it again",
        vec![ToolFault::new("build-output-missing", "the same command, which builds it again")]
    ),
    pending_unshaped_fault: ("not a tool fault", vec![]),
}

#[test]
fn take_leaves_the_unkept_line_to_the_batch() {
    let case = TestCase { id: "p:t".into(), runner: "p".into(), kind: TestKind::Pytest { node: "t".into() } };
    for (message, reason) in [
        ("t.py changed while p:t ran. Prove again when nothing is editing the tree.", Unkept::Changed("t.py".into())),
        ("t.py changed after p:t was built. Prove again when nothing is editing the tree.", Unkept::Changed("t.py".into())),
        ("late reports", Unkept::LateReports),
    ] {
        let mut report = Report::default();
        let mut left = Left::default();
        let db = Memory::default();
        let latch = Latch::default();
        let error = RunError::from(Ending::Pending {
            message: message.into(), fault: None, tracer_fault: false, unkept: Some(reason),
            retry_on_change: None, reads: Vec::new(),
        });
        for _ in 0..2 {
            assert_eq!(left.take(&db, &case, &[], Some(Err(error.clone())), &mut report, (&latch, &Allowance::new(&Unbounded, &ChecksPassed))), Ok(None), "{message}");
        }
        assert_eq!(report.pending, vec![(case.clone(), vec![]), (case.clone(), vec![])], "{message}");
        assert_eq!(report.findings, Vec::<String>::new(), "{message}");
        assert_eq!(report.unkept_line, None, "{message}");
    }
}

#[test]
fn take_distinguishes_missing_ambiguous_and_gone_results() {
    use cjin_store::{History, Observations};

    let case = TestCase { id: "p:t".into(), runner: "p".into(), kind: TestKind::Pytest { node: "t".into() } };
    let started = std::time::UNIX_EPOCH + std::time::Duration::from_secs(20);
    let started_monotonic = std::time::Instant::now();
    let ended_at = started + std::time::Duration::from_millis(1);
    let ended_monotonic = started_monotonic + std::time::Duration::from_millis(1);
    let kept = |output: &str| Some(TestRun {
        started, started_monotonic, ended_at, ended_monotonic, evidence: Default::default(), build_records: Default::default(),
        reason: Some(Reason::Reported), outcome: "fail".into(), output: output.into(), duration_ms: Some(1), file_duration_ms: None,
        why: "assertion failed".into(), rows: vec![], group: None, leftovers: vec![], input_gap: 0,
        untracked: Vec::new(), fault: None,
    });
    let pass = || Some(TestRun {
        started, started_monotonic, ended_at, ended_monotonic, evidence: Default::default(), build_records: Default::default(),
        reason: Some(Reason::Reported), outcome: "pass".into(), output: String::new(), duration_ms: Some(1), file_duration_ms: None,
        why: String::new(), rows: vec![], group: None, leftovers: vec![], input_gap: 0,
        untracked: Vec::new(), fault: None,
    });
    let unknown = |reason| Some(TestRun {
        started, started_monotonic, ended_at, ended_monotonic, evidence: Default::default(), build_records: Default::default(),
        reason: Some(reason), outcome: "error".into(), output: String::new(), duration_ms: None, file_duration_ms: None,
        why: "the runner gave no result for it, so it is an error and never a pass".into(),
        rows: vec![], group: None, leftovers: vec![], input_gap: 0,
        untracked: Vec::new(), fault: None,
    });
    let gone = "dropped p:t: the run of its file collected no test by that id, so it is gone and nothing is stored for it";
    for (error, expected, findings, pending) in [
        (RunError::no_result("p:t", Reason::Exit(3), ""), unknown(Reason::Exit(3)), vec!["unknown test p:t"], false),
        (RunError::no_result("p:t", Reason::Exit(3), "line a\nline b\n"),
            unknown(Reason::Exit(3)).map(|run| TestRun { output: "line a\nline b\n".into(), ..run }), vec!["unknown test p:t"], false),
        (RunError::no_result("p:t", Reason::Signal("SIGKILL".into()), ""), unknown(Reason::Signal("SIGKILL".into())), vec!["unknown test p:t"], false),
        (RunError::from(Ending::Partial).with_kept(vec![]), unknown(Reason::Unclear), vec!["unknown test p:t"], false),
        (RunError::from(Ending::Partial).with_kept(vec![kept("boom"), kept("bang")]), kept("boom"), vec![], false),
        (RunError::from(Ending::Partial).with_kept(vec![pass(), None, kept("bang")]), unknown(Reason::Unclear), vec!["unknown test p:t"], false),
        (RunError::from(Ending::Partial).with_kept(vec![pass(), pass()]), unknown(Reason::Unclear), vec!["unknown test p:t"], false),
        (RunError::gone("p:t"), None, vec![gone], false),
        (RunError::from(Ending::NotStarted { message: "not launched".into() }), None, vec![], true),
    ] {
        let mut report = Report::default();
        let mut left = Left::default();
        let db = Memory::default();
        let latch = Latch::default();
        for _ in 0..2 {
            left.missing_times.lock().unwrap().insert(Left::occurrence(&case), (started, started_monotonic, ended_at, ended_monotonic));
            report.pending.clear();
            let result = left.take(&db, &case, &["time bound".into()], Some(Err(error.clone())), &mut report, (&latch, &Allowance::new(&Unbounded, &ChecksPassed))).unwrap();
            let expected_pending = if pending { vec![(case.clone(), vec!["time bound".into()])] } else { vec![] };
            assert_eq!(report.pending, expected_pending, "{error:?}");
            assert_eq!(report.findings, findings, "{error:?}");
            assert!(report.faults.is_empty(), "{error:?}");
            assert_eq!(result, expected, "{error:?}");
            if pending {
                assert_eq!(left.stopped, 0);
                assert_eq!(left.stop.kind(), None);
                assert!(left.result.is_ok());
                let tests = ["p:t".into()];
                assert!(db.pending_of(&tests).unwrap().is_empty());
                assert!(db.observations_of(&tests).unwrap().is_empty());
            }
        }
    }
}

#[test]
fn take_keeps_independent_callback_windows_for_two_occurrences_of_the_same_id() {
    use std::time::{Duration, Instant, UNIX_EPOCH};
    let first = TestCase { id: "p:t".into(), runner: "p".into(), kind: TestKind::Pytest { node: "t".into() } };
    let second = first.clone();
    let mut left = Left::default();
    let mut report = Report::default();
    let start = UNIX_EPOCH + Duration::from_secs(10);
    let at = Instant::now();
    let step = Duration::from_secs(1);
    let early = (start, at, start + step, at + step);
    let late = (start + step, at + step, start + 2 * step, at + 2 * step);
    left.missing_times.lock().unwrap().extend([
        (Left::occurrence(&first), early), (Left::occurrence(&second), late),
    ]);
    let db = Memory::default();
    let latch = Latch::default();
    let permit = Allowance::new(&Unbounded, &ChecksPassed);
    for (case, error, window) in [
        (&second, RunError::from(Ending::Partial), late),
        (&first, RunError::unknown(&first.id), early),
    ] {
        let run = left.take(&db, case, &[], Some(Err(error)), &mut report, (&latch, &permit)).unwrap().unwrap();
        assert_eq!(run.outcome, "error");
        assert_eq!((run.started, run.started_monotonic, run.ended_at, run.ended_monotonic), window);
    }
    report.findings.clear();
    let untimed = Some(Err(RunError::unknown(&first.id)));
    assert_eq!(left.take(&db, &first, &["requested".into()], untimed, &mut report, (&latch, &permit)), Ok(None));
    assert_eq!(report.pending, vec![(first.clone(), vec![String::from("requested")])]);
    assert!(report.findings.iter().any(|line| line.contains(&first.id)));
}

#[test]
fn take_ranks_failed_wait_faults_and_leaves_unreported_cases_pending() {
    let case = TestCase { id: "p:t".into(), runner: "p".into(), kind: TestKind::Pytest { node: "t".into() } };
    let fault = cjin_runner::MetFault::new("pytest", "pytest", "wait failed", "internal", std::time::Instant::now());
    let message = "pytest: pytest: wait failed: no result; the next call runs it";
    let run = TestRun {
        started: std::time::UNIX_EPOCH, started_monotonic: fault.met,
        ended_at: std::time::UNIX_EPOCH, ended_monotonic: fault.met, evidence: Default::default(), build_records: Default::default(),
        reason: Some(Reason::Reported), outcome: "pass".into(), output: String::new(), duration_ms: Some(1), file_duration_ms: None,
        why: String::new(), rows: vec![], group: None, leftovers: vec![], input_gap: 0,
        untracked: vec![], fault: Some(fault.clone()),
    };
    for (label, attempt, has_run, has_fault) in [
        ("unfinished with fault", Err(RunError::from(Ending::Unfinished { message: message.into() }).with_kept(vec![]).with_fault(Some(fault.clone()))), false, true),
        ("unfinished without fault", Err(RunError::from(Ending::Unfinished { message: message.into() }).with_kept(vec![])), false, false),
        ("reported with fault", Ok(run.clone()), true, true),
    ] {
        let mut report = Report::default();
        let mut left = Left::default();
        let result = left.take(&Memory::default(), &case, &[], Some(attempt), &mut report, (&Latch::default(), &Allowance::new(&Unbounded, &ChecksPassed))).unwrap();
        assert_eq!(result, has_run.then(|| TestRun { fault: None, ..run.clone() }), "{label}");
        assert_eq!(report.pending.len(), usize::from(!has_run), "{label}");
        if !has_run {
            assert_eq!(report.pending[0].0, case, "{label}");
            assert!(report.findings.iter().any(|finding| finding.contains(message)), "{label}");
        }
        assert_eq!(left.stopped, 0, "{label}");
        assert_eq!(left.stop.kind(), None, "{label}");
        assert_eq!(report.faults.iter().map(|f| f.reason.as_str()).collect::<Vec<_>>(), if has_fault { vec!["internal"] } else { vec![] }, "{label}");
        assert_eq!(report.faults_outrank(), has_fault, "{label}");
        if has_fault {
            assert!(report.findings.contains(&fault.cause), "{label}");
        }
    }
}

#[test]
fn take_faults_a_missing_file_and_stores_nothing() {
    use cjin_store::{History, Observations};

    let db = Memory::default();
    let case = TestCase { id: "p:t".into(), runner: "p".into(), kind: TestKind::Pytest { node: "t.py".into() } };
    let mut report = Report { findings: vec!["existing".into()], ..Report::default() };
    let error = RunError::from(Ending::FileNotFound { file: "t.py".into(), message: "t.py not found".into() });
    let result = Left::default().take(&db, &case, &[], Some(Err(error)), &mut report, (&Latch::default(), &Allowance::new(&Unbounded, &ChecksPassed)));
    assert_eq!(result, Ok(None));
    assert_eq!(report.pending, vec![(case, vec!["t.py not found".into()])]);
    assert_eq!(report.findings, ["existing", "t.py not found"]);
    assert_eq!(report.faults.iter().map(|fault| fault.reason.as_str()).collect::<Vec<_>>(), ["test-file-missing"]);
    assert_eq!(report.faults[0].paths, ["t.py"]);
    let tests = ["p:t".into()];
    assert!(db.pending_of(&tests).unwrap().is_empty());
    assert!(db.observations_of(&tests).unwrap().is_empty());
}

#[test]
fn take_counts_a_run_ended_by_a_stop_and_keeps_no_result() {
    let case = TestCase { id: "p:a.py::t".into(), runner: "p".into(), kind: TestKind::Pytest { node: "a.py::t".into() } };
    let stopped = told_to_stop(&case.id);
    let met = std::time::Instant::now();
    let late = cjin_runner::MetFault::new("python3", "pytest", "not installed", "tool-missing", met);
    let (no_temp, cause) = ToolFault::no_temp_folder(std::path::Path::new("/tmp/x"), &std::io::Error::other("denied"));
    let no_temp = no_temp.error(&cause);
    for (label, error, kind, ended, failed, expected_late) in [
        ("a test run the stop ended", RunError::from(Ending::Bounded { message: stopped.clone(), stop: StopKind::Ended }).with_kept(vec![None]), Some(StopKind::Ended), 1, false, vec![]),
        ("a start the bound cut counts no run", RunError::from(Ending::NeverStarted { message: stopped.clone(), stop: StopKind::Bound }).with_fault(Some(late.clone())),
            Some(StopKind::Bound), 0, false, vec![cjin_report::LateFault { fault: late.fault.clone(), met }]),
        ("told before start counts no run", RunError::from(Ending::NeverStarted { message: stopped.clone(), stop: StopKind::Refused }),
            Some(StopKind::Refused), 0, false, vec![]),
        ("a build the stop ended", RunError::from(Ending::NeverStarted { message: stopped.clone(), stop: StopKind::Ended }),
            Some(StopKind::Ended), 0, false, vec![]),
        ("a launch fault with no exit-one prefix", RunError::from(Ending::Fatal("cargo build exited with exit status: 101".into())), None, 0, false, vec![]),
        ("a launch fault quoting a stop", RunError::from(Ending::Fatal(format!("Cargo build failed: {stopped}"))), None, 0, false, vec![]),
        ("a failed build", RunError::from(Ending::Fatal("1:Cargo build failed".into())), None, 0, false, vec![]),
        ("a fatal matching a stop exactly", RunError::from(Ending::Fatal(stopped.clone())), None, 0, false, vec![]),
        ("no temp folder", RunError::from(Ending::Fatal(no_temp.clone())), None, 0, true, vec![]),
    ] {
        let mut left = Left::default();
        let mut report = Report::default();
        let fatal = matches!(error.ending, Ending::Fatal(_));
        let taken = left.take(&Memory::default(), &case, &[], Some(Err(error)), &mut report, (&Latch::default(), &Allowance::new(&Unbounded, &ChecksPassed)));
        assert_eq!(taken.is_err(), failed, "{label}");
        assert!(matches!(taken, Ok(None) | Err(())), "{label}");
        assert_eq!(left.stopped, ended, "{label}");
        assert_eq!(report.late_faults, expected_late, "{label}");
        assert_eq!(left.result.is_err(), failed, "{label}");
        let build = label == "a failed build";
        assert_eq!(left.scoped.len(), usize::from(fatal && !failed && !build), "{label}");
        assert_eq!(left.build_failed.is_some(), build, "{label}");
        assert_eq!(report.pending.len(), 1, "{label}");
        assert_eq!(left.stop.kind(), kind, "{label}");
        let named: Vec<String> = if expected_late.is_empty() { vec![] } else { vec!["python3: pytest: not installed".into()] };
        assert_eq!(report.findings, named, "{label}");
    }
}

#[test]
fn take_keeps_a_launch_tool_fault_for_its_runner_and_leaves_the_case_pending() {
    let case = TestCase { id: "p:t".into(), runner: "p".into(), kind: TestKind::Pytest { node: "t".into() } };
    let at = std::time::Instant::now();
    let met = cjin_runner::MetFault::new("swift", "swift test", "wait failed", "tool-failed", at);
    let expected = crate::failure::Failure {
        line: met.fault.error("swift: swift test: wait failed"), at: Some(at), fault: Some(met.fault.clone()),
    };
    let error = RunError::from(Ending::Fatal(met.cause.clone())).with_fault(Some(met));
    let mut left = Left::default();
    let mut report = Report::default();
    let why = vec!["new test".to_string()];
    assert_eq!(left.take(&Memory::default(), &case, &why, Some(Err(error)), &mut report, (&Latch::default(), &Allowance::new(&Unbounded, &ChecksPassed))), Ok(None));
    assert_eq!(left.result, Ok(()));
    assert_eq!(left.scoped, vec![expected]);
    assert_eq!(report.pending, vec![(case, why)]);
}

#[test]
fn take_returns_a_pending_kept_failure_and_keeps_its_fault_context() {
    use cjin_store::History;

    let case = TestCase { id: "p:t".into(), runner: "p".into(), kind: TestKind::Pytest { node: "t".into() } };
    let at = std::time::Instant::now();
    let marked = cjin_runner::MetFault::new("swift", "swift test", "wait failed", "tool-failed", at);
    let carried = cjin_runner::MetFault::new("pytest", "pytest", "wait failed", "internal", at);
    let failed = TestRun {
        started: std::time::UNIX_EPOCH, started_monotonic: at,
        ended_at: std::time::UNIX_EPOCH, ended_monotonic: at, evidence: Default::default(), build_records: Default::default(),
        reason: Some(Reason::Reported), outcome: "fail".into(), output: "boom".into(), duration_ms: Some(1), file_duration_ms: None,
        why: "assertion failed".into(), rows: vec![], group: None, leftovers: vec![], input_gap: 0,
        untracked: vec![], fault: None,
    };
    let missing = "4:missing program in build folder\ntool fault: build-output-missing; slower path: the same command, which builds it again";
    let rebuild = ToolFault::new("build-output-missing", "the same command, which builds it again");
    for (label, unkept, fault, tracer_fault, mark, run_fault, faults, findings) in [
        ("changed input", Some(Unkept::Changed("t.py".into())), None, false, None, None, vec![], vec![]),
        ("late reports with a tool fault", Some(Unkept::LateReports), Some(missing), false, None, None, vec![rebuild], vec![]),
        ("no unkept reason with a mark fault", None, None, true, Some(marked.clone()), None, vec![], vec!["not run".to_string()]),
        ("the kept run carries a fault", Some(Unkept::LateReports), None, false, None, Some(carried.clone()),
            vec![carried.fault.clone()], vec![carried.cause.clone()]),
    ] {
        let mut report = Report::default();
        let mut left = Left::default();
        let db = Memory::default();
        let error = RunError::from(Ending::Pending {
            message: "not run".into(), fault: fault.map(String::from), tracer_fault,
            unkept, retry_on_change: Some(Vec::new()), reads: Vec::new(),
        }).with_kept(vec![Some(TestRun { fault: run_fault, ..failed.clone() })]).with_fault(mark.clone());
        let result = left.take(&db, &case, &[], Some(Err(error)), &mut report, (&Latch::default(), &Allowance::new(&Unbounded, &ChecksPassed)));
        assert_eq!(result, Ok(Some(failed.clone())), "{label}");
        assert!(report.pending.is_empty(), "{label}");
        assert!(db.pending_of(&["p:t".into()]).unwrap().is_empty(), "{label}");
        assert_eq!(report.faults_outrank(), !faults.is_empty(), "{label}");
        assert_eq!(report.faults, faults, "{label}");
        assert_eq!(report.findings, findings, "{label}");
        assert_eq!(left.faults.get("p:t").map(String::as_str), fault, "{label}");
        assert_eq!(left.pending_faults, mark.into_iter().collect::<Vec<_>>(), "{label}");
        assert_eq!(left.tracer_fault, tracer_fault, "{label}");
    }
}

#[test]
fn take_saves_a_pending_with_no_kept_run_for_a_retry() {
    use cjin_store::History;

    let case = TestCase { id: "p:t".into(), runner: "p".into(), kind: TestKind::Pytest { node: "t".into() } };
    let mut report = Report::default();
    let db = Memory::default();
    let error = RunError::from(Ending::Pending {
        message: "not run".into(), fault: None, tracer_fault: false,
        unkept: Some(Unkept::LateReports), retry_on_change: Some(Vec::new()), reads: Vec::new(),
    }).with_kept(vec![None]);
    let result = Left::default().take(&db, &case, &[], Some(Err(error)), &mut report, (&Latch::default(), &Allowance::new(&Unbounded, &ChecksPassed)));
    assert_eq!(result, Ok(None));
    assert_eq!(report.pending, vec![(case, vec!["not run".into()])]);
    assert!(!db.pending_of(&["p:t".into()]).unwrap().is_empty());
}
