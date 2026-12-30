// codechi:test zit
use cjin_cases::{TestCase, TestKind, ToolFault};
use cjin_launch::Launch;
use cjin_report::Report;
use cjin_runner::{Allowance, ChecksPassed, Ending, MetFault, Permit, RunError, RunFault, TestRun, Unbounded};
use std::sync::Mutex;
use std::time::Instant;
use store_memory::Memory;

#[path = "support/files_of.rs"]
mod files_of;
use files_of::files_of;

fn passed() -> TestRun {
    TestRun {
        started: std::time::UNIX_EPOCH, started_monotonic: Instant::now(),
        ended_at: std::time::UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
        reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: Some(1), file_duration_ms: None, rows: vec![], group: None, untracked: Vec::new(), fault: None,
    }
}

#[test]
fn a_tool_fault_at_one_runners_launch_ends_only_that_runners_launches() {
    let in_runner = |runner: &str, file: &str| {
        let node = format!("{file}::test_0");
        (TestCase { id: format!("{runner}:{node}"), runner: runner.into(), kind: TestKind::Pytest { node } }, vec![])
    };
    let cases = [in_runner("p", "a.py"), in_runner("p", "a2.py"), in_runner("q", "b.py")];
    let missing = MetFault::new("python3", "pytest", "not installed", "tool-missing", Instant::now());
    let (fault, cause) = ToolFault::no_temp_folder(std::path::Path::new("/tmp/x"), &std::io::Error::other("denied"));
    let no_temp = MetFault { fault, cause, met: Instant::now() };
    let too_many = "4:p:a.py::test_0: the runner handed back 2 results for 1 test after no result; none is kept\n".to_string()
        + &ToolFault::internal().line();
    let fatal = |met: &MetFault| RunError::from(Ending::Fatal(met.cause.clone())).with_fault(Some(met.clone()));
    for (label, error, line, calls_expected, ran_expected, pending_expected) in [
        ("tool missing", fatal(&missing), missing.fault.error(&missing.cause),
            vec!["a.py", "b.py"], vec!["q:b.py::test_0"], vec!["p:a.py::test_0", "p:a2.py::test_0"]),
        ("too many results", RunError::from(Ending::Unfinished { message: "no result".into() })
            .with_kept(vec![Some(passed()), Some(passed())]), too_many,
            vec!["a.py", "b.py"], vec!["q:b.py::test_0"], vec!["p:a.py::test_0", "p:a2.py::test_0"]),
        ("no temp folder", fatal(&no_temp), no_temp.fault.error(&no_temp.cause),
            vec!["a.py"], vec![], vec!["p:a.py::test_0", "p:a2.py::test_0", "q:b.py::test_0"]),
    ] {
        let mut launch = Launch { files: files_of(&cases), ..Launch::default() };
        let mut report = Report::default();
        let permit = Allowance::new(&Unbounded, &ChecksPassed);
        let calls = Mutex::new(Vec::new());
        let db = Memory::default();
        let result = launch.run(&db, &db, "test", &cases, &mut report, 1, &permit,
            |_| (".".into(), None), |unit| {
                calls.lock().unwrap().push(unit[0].file());
                if unit[0].runner == "p" {
                    return Err(error.clone());
                }
                permit.start(unit)?;
                permit.started();
                Ok(unit.iter().map(|_| passed()).collect())
            });
        assert_eq!(result, Err(RunFault::Failed(line)), "{label}");
        assert_eq!(calls.into_inner().unwrap(), calls_expected, "{label}");
        assert_eq!(report.ran.iter().map(|run| run.case.id.as_str()).collect::<Vec<_>>(), ran_expected, "{label}");
        let mut pending: Vec<_> = report.pending.iter().map(|(case, _)| case.id.as_str()).collect();
        pending.sort_unstable();
        assert_eq!(pending, pending_expected, "{label}");
    }
}
